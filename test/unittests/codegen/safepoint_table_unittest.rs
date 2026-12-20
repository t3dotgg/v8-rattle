// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/safepoint-table-unittest.cc

use crate::lib::__algorithm::copy::__Cr_copy_T_T_T_128_ab743;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0572, unique_ptr_7603, unique_ptr_7d72, unique_ptr_88fd, unique_ptr_AssemblerBuffer,
    unique_ptr_acff, unique_ptr_b199,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_i32_50d3};
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::codegen::assembler::{
    AssemblerBase, AssemblerBuffer, AssemblerBuffer_vtable, AssemblerOptions, builtin_call_jump_mode,
};
use crate::src::codegen::safepoint_table::{
    CompareAndCreateXorPatch, DecodeSafepointEntry_0, DecodeSafepointEntry_1, EncodeSafepointEntry, SafepointEntry,
    SafepointTable, SafepointTableBuilder, SafepointTableBuilder_Safepoint,
};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{kBitsPerByte, kMaxUInt32_};
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::{BitVector, BitVector_IteratorBase, BitVector_Iterator_, GrowableBitVector};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithZone;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{InRange_i32, SetOf_InRangeImpl_i32};
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::AssociativeContainerOfImpl_set_i32_InRangeImpl_i32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixture_vtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistrationWithFixture, Registration_5488, Registration_a9a6, internal_DefaultRegistrationBase_3fa65,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_CreatePatch_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_CreatePatch_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTableTest_CreatePatch_Test),
    pub delete: unsafe fn(*mut SafepointTableTest_CreatePatch_Test),
    pub SetUp: unsafe fn(*mut SafepointTableTest_CreatePatch_Test),
    pub TearDown: unsafe fn(*mut SafepointTableTest_CreatePatch_Test),
    pub TestBody: unsafe fn(*mut SafepointTableTest_CreatePatch_Test),
    pub Setup: unsafe fn(*mut SafepointTableTest_CreatePatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableTest_CreatePatch_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTest_CreatePatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTest_CreatePatch_Test_vtable {
        destroy: SafepointTableTest_CreatePatch_Test::dtor,
        delete: |p0| unsafe {
            SafepointTableTest_CreatePatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTableTest_CreatePatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTableTest_CreatePatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTableTest_CreatePatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSize: i32 = 200;
        const { assert!(200 >= size_of::<usize>() * 3 * kBitsPerByte as usize) };
        rt::local!(empty, GrowableBitVector);
        GrowableBitVector::ctor_i32(
            empty,
            0,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(u, GrowableBitVector);
        GrowableBitVector::ctor_i32(
            u,
            kSize,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(v, GrowableBitVector);
        GrowableBitVector::ctor_i32(
            v,
            kSize,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        rt::local!(w, GrowableBitVector);
        GrowableBitVector::ctor_i32(
            w,
            kSize,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        GrowableBitVector::Add(
            u,
            80,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        GrowableBitVector::Add(
            v,
            80,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        GrowableBitVector::Add(
            w,
            5,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let mut common_prefix_bits: u32 = 0;
        let mut patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kMaxUInt32".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                kMaxUInt32_.p(),
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<BitVector>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"patch".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                patch,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Difference to empty vector.
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            empty,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"80u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &80,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"patch->length()".as_ptr(),
                &1,
                &BitVector::length(patch),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 0)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        37,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Empty vector's difference to a non-empty vector.
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            u,
            empty,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"80u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &80,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"patch->length()".as_ptr(),
                &1,
                &BitVector::length(patch),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 0)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        43,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        // Difference 0->1 near the beginning.
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            empty,
            w,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &5,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_27, Message);
                    rt::temp!(t_29, AssertHelper);
                    Message::ctor(t_27.p());
                    let a_28 = t_27.live() as *const Message;
                    AssertHelper::ctor(
                        t_29.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_29.live(), a_28);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"patch->length()".as_ptr(),
                &1,
                &BitVector::length(patch),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 0)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_36, basic_string<i8>);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        49,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        // Difference in the middle of the second word.
        GrowableBitVector::Add(
            v,
            81,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        GrowableBitVector::Add(
            v,
            191,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"81u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &81,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"192 - 81".as_ptr(),
                c"patch->length()".as_ptr(),
                &(192 - 81),
                &BitVector::length(patch),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 81 - 81)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_46, basic_string<i8>);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        57,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_46.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(81 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_46.live()
                        }),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 191 - 81)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_47, Message);
                    rt::temp!(t_50, basic_string<i8>);
                    rt::temp!(t_49, AssertHelper);
                    Message::ctor(t_47.p());
                    let a_48 = t_47.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_49.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_50.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(191 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_50.live()
                        }),
                    );
                    AssertHelper::op_assign(t_49.live(), a_48);
                }
            }
        }
        // Now with identical tails and only a small difference in the middle.
        GrowableBitVector::Add(
            v,
            83,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        GrowableBitVector::Add(
            u,
            191,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"81u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &81,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"patch->length()".as_ptr(),
                &3,
                &BitVector::length(patch),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 81 - 81)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_60, basic_string<i8>);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        66,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_60.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(81 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_60.live()
                        }),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 83 - 81)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_64, basic_string<i8>);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        67,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_64.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(83 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_64.live()
                        }),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        // Difference 1->0 at the beginning of the second word.
        GrowableBitVector::Add(
            u,
            64,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &64,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"84 - 64".as_ptr(),
                c"patch->length()".as_ptr(),
                &(84 - 64),
                &BitVector::length(patch),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 64 - 64)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_74, basic_string<i8>);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_74.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(64 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_74.live()
                        }),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 80 - 64)),
                expected_result: false,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_75, Message);
                    rt::temp!(t_78, basic_string<i8>);
                    rt::temp!(t_77, AssertHelper);
                    Message::ctor(t_75.p());
                    let a_76 = t_75.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_77.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_78.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(80 - 64)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_78.live()
                        }),
                    );
                    AssertHelper::op_assign(t_77.live(), a_76);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 81 - 64)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_82, basic_string<i8>);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_82.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(81 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_82.live()
                        }),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 83 - 64)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_86, basic_string<i8>);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        77,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_86.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(83 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_86.live()
                        }),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        // Both contain a very high bit.
        GrowableBitVector::Add(
            u,
            1023,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        GrowableBitVector::Add(
            v,
            1023,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &64,
                &raw const common_prefix_bits,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"84 - 64".as_ptr(),
                c"patch->length()".as_ptr(),
                &(84 - 64),
                &BitVector::length(patch),
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 64 - 64)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_96, basic_string<i8>);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        85,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_96.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(64 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_96.live()
                        }),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BitVector::Contains(patch, 83 - 64)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, basic_string<i8>);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        86,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(83 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
    }
}

pub static SafepointTableTest_CreatePatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTableTest_CreatePatch_Test_test_info_() {
    *SafepointTableTest_CreatePatch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_acff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CreatePatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_acff::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SafepointTableTest_CreatePatch_Test>>(TestFactoryImpl::<
                        SafepointTableTest_CreatePatch_Test,
                    >::internal_new_64e84(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTest_CreatePatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableFuzzTest {
    pub base_TestWithZone: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
    pub base_PerFuzzTestFixture: PerFuzzTestFixture,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableFuzzTest_vtable {
    pub destroy: unsafe fn(*mut SafepointTableFuzzTest),
    pub delete: unsafe fn(*mut SafepointTableFuzzTest),
    pub SetUp: unsafe fn(*mut SafepointTableFuzzTest),
    pub TearDown: unsafe fn(*mut SafepointTableFuzzTest),
    pub TestBody: unsafe fn(*mut SafepointTableFuzzTest),
    pub Setup: unsafe fn(*mut SafepointTableFuzzTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableFuzzTest_VTABLE: rt::Const<(
    rt::VTableOf<SafepointTableFuzzTest_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SafepointTableFuzzTest_vtable {
            destroy: SafepointTableFuzzTest::dtor,
            delete: |p0| unsafe {
                SafepointTableFuzzTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                )
            },
            TestBody: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TestBody(
                    p0 as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                )
            },
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture) as isize),
            -(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture) as isize),
        ],
        offset_to_top: -(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixture_vtable {
            destroy: |p0| unsafe {
                SafepointTableFuzzTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture))
                        as *mut SafepointTableFuzzTest,
                )
            },
            delete: |p0| unsafe {
                SafepointTableFuzzTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture))
                        as *mut SafepointTableFuzzTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SafepointTableFuzzTest, base_PerFuzzTestFixture)) as *mut rt::c_void
                );
            },
            SetUp: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture
                )
            },
            TearDown: |p0| unsafe {
                GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture
                )
            },
        },
    },
));

static SafepointTableFuzzTest_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable, 1>,
    rt::VTableOf<PerFuzzTestFixture_vtable, 3>,
)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [120],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture_vtable {
                destroy: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor,
                delete: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp,
                TearDown: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown,
                TestBody: GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TestBody,
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
                _of: std::marker::PhantomData,
            },
        },
        rt::VTableOf {
            offsets: [-120, -120, -120],
            offset_to_top: -120,
            type_info: std::ptr::null(),
            slots: PerFuzzTestFixture_vtable {
                destroy: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    ))
                        as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture)
                },
                delete: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    ))
                        as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    )) as *mut rt::c_void);
                },
                SetUp: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::SetUp((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    ))
                        as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture)
                },
                TearDown: |p0| unsafe {
                    GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::TearDown((p0 as *mut u8).sub(offset_of!(
                        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
                        base_PerFuzzTestFixture
                    ))
                        as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture)
                },
            },
        },
    ));
pub static SafepointTableFuzzTest_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    &raw const SafepointTableFuzzTest_VTABLE.0.0.slots as *const rt::Table,
    &raw const SafepointTableFuzzTest_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const SafepointTableFuzzTest_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const SafepointTableFuzzTest_VTABLE.0.1.slots as *const rt::Table,
]);

impl SafepointTableFuzzTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::ctor_base(this, SafepointTableFuzzTest_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn ctor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::ctor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::dtor_base(this, SafepointTableFuzzTest_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::dtor(
            (this as *mut u8).add(offset_of!(Self, base_PerFuzzTestFixture)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn dtor_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture::dtor_base(
            this as *mut GoogleTestFixtureAdapter_TestWithZone_PerFuzzTestFixture,
            vtt.add(1),
        );
    }

    #[inline]
    pub unsafe fn TestXorPatch(this: *mut Self, bits_a: *const set_i32, bits_b: *const set_i32) {
        rt::local!(a, GrowableBitVector);
        GrowableBitVector::ctor(a);
        let mut begin_1 = set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(bits_a);
        let end_1 = set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(bits_a);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_1, end_1) {
            let mut bit = *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_1);
            GrowableBitVector::Add(
                a,
                bit,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_1);
        }
        rt::local!(b, GrowableBitVector);
        GrowableBitVector::ctor(b);
        let mut begin_2 = set_i32::__Cr_begin_const_c3da7::<__Cr___tree_node_51565<i32>>(bits_b);
        let end_2 = set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(bits_b);
        while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(begin_2, end_2) {
            let mut bit = *__tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const begin_2);
            GrowableBitVector::Add(
                b,
                bit,
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            __tree_const_iterator_i32_50d3::op_inc(&raw mut begin_2);
        }
        let mut common_prefix_bits: u32 = 0;
        let xor_patch = CompareAndCreateXorPatch(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            b,
            a,
            &raw mut common_prefix_bits,
        );
        rt::local!(patched_a, set_i32);
        set_i32::ctor_set_i32_ref(patched_a, bits_a);
        let _patched_a = rt::guard(patched_a);
        if !xor_patch.is_null() {
            // Apply patch to `patched_a`. That should result in `b`.
            let mut begin_3 = BitVector::begin(xor_patch);
            let end_3 = BitVector::end(xor_patch);
            while !BitVector_IteratorBase::op_eq(&raw const begin_3.base, &raw const end_3.base) {
                let mut bit = BitVector_IteratorBase::op_deref(&raw const begin_3.base);
                bit = bit.wrapping_add(common_prefix_bits as i32);
                if set_i32::erase_i32_ref(patched_a, &raw const bit) == 0 {
                    set_i32::__Cr_insert_i32_ref_4ba5f(patched_a, &raw const bit);
                }
                BitVector_Iterator_::op_inc(&raw mut begin_3);
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_u32(
                    &raw mut gtest_ar,
                    c"kMaxUInt32".as_ptr(),
                    c"common_prefix_bits".as_ptr(),
                    kMaxUInt32_.p(),
                    &raw const common_prefix_bits,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_set_i32_set_i32(
                &raw mut gtest_ar,
                c"patched_a".as_ptr(),
                c"bits_b".as_ptr(),
                patched_a,
                bits_b,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static fuzztest_reg___SafepointTableFuzzTest___TestXorPatch: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SafepointTableFuzzTest___TestXorPatch() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_5488);
        rt::temp!(t_7, InRangeImpl<i32>);
        rt::temp!(t_6, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
        rt::temp!(t_9, InRangeImpl<i32>);
        rt::temp!(t_8, AssociativeContainerOfImpl_set_i32_InRangeImpl_i32);
        rt::temp!(t_1, Registration_a9a6);
        *RegistrationToken::op_assign_9ef5(&mut RegistrationToken { _empty: 0 }, {
            Registration_5488::WithDomains_6c8c(
                t_1.p(),
                {
                    GetRegistrationWithFixture::<
                        SafepointTableFuzzTest,
                        internal_DefaultRegistrationBase_3fa65<set_i32, set_i32>,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"SafepointTableFuzzTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"TestXorPatch".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        117,
                        rt::MemberFn::new(
                            SafepointTableFuzzTest::TestXorPatch
                                as unsafe fn(*mut SafepointTableFuzzTest, *const set_i32, *const set_i32),
                        ),
                    );
                    t_2.live()
                },
                {
                    SetOf_InRangeImpl_i32(t_6.p(), {
                        InRange_i32(t_7.p(), 0, 1 << 16);
                        t_7.live()
                    });
                    t_6.live()
                },
                {
                    SetOf_InRangeImpl_i32(t_8.p(), {
                        InRange_i32(t_9.p(), 0, 1 << 16);
                        t_9.live()
                    });
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}

pub unsafe fn Contains(bit_vector: base_Vector_d161b<u8>, bit: i32) -> bool {
    let byte_index = (bit / kBitsPerByte) as usize;
    let bit_index = (bit % kBitsPerByte) as usize;
    if byte_index >= bit_vector.size() {
        return false;
    }
    (*bit_vector.op_index(byte_index) as i32 & 1i32.wrapping_shl(bit_index as u32)) != 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_NoTaggedSlots_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_NoTaggedSlots_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTableTest_NoTaggedSlots_Test),
    pub delete: unsafe fn(*mut SafepointTableTest_NoTaggedSlots_Test),
    pub SetUp: unsafe fn(*mut SafepointTableTest_NoTaggedSlots_Test),
    pub TearDown: unsafe fn(*mut SafepointTableTest_NoTaggedSlots_Test),
    pub TestBody: unsafe fn(*mut SafepointTableTest_NoTaggedSlots_Test),
    pub Setup: unsafe fn(*mut SafepointTableTest_NoTaggedSlots_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableTest_NoTaggedSlots_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTest_NoTaggedSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTest_NoTaggedSlots_Test_vtable {
        destroy: SafepointTableTest_NoTaggedSlots_Test::dtor,
        delete: |p0| unsafe {
            SafepointTableTest_NoTaggedSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTableTest_NoTaggedSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTableTest_NoTaggedSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTableTest_NoTaggedSlots_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, SafepointTableBuilder);
        SafepointTableBuilder::ctor(
            builder,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let _builder = rt::guard(builder);
        rt::local!(assembler, Assembler);
        Assembler::ctor(
            assembler,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _assembler = rt::guard(assembler);
        // Define a few safepoints, but without any tagged slots. They can all get
        // deduplicated to an empty entry.
        {
            rt::temp!(t_1, SafepointTableBuilder_Safepoint);
            SafepointTableBuilder::DefineSafepoint(t_1.p(), builder, assembler, 10);
            t_1.live();
        }
        {
            rt::temp!(t_2, SafepointTableBuilder_Safepoint);
            SafepointTableBuilder::DefineSafepoint(t_2.p(), builder, assembler, 20);
            t_2.live();
        }
        SafepointTableBuilder::Emit(builder, assembler, SafepointTableTest_NoTaggedSlots_Test_TestBody_kStackSlotCount);
        let mut fake_code = AssemblerBase::ReleaseBuffer(assembler as *mut AssemblerBase);
        let _fake_code = rt::guard(&raw mut fake_code);
        let this_3 = fake_code.op_arrow() as *const AssemblerBuffer;
        let instruction_start = ((**(this_3 as *const *const AssemblerBuffer_vtable)).start)(this_3) as usize;
        let safepoint_table_start = instruction_start.wrapping_add((*builder).base.safepoint_table_offset() as usize);
        let mut table = rt::room!(SafepointTable);
        SafepointTable::ForTest(&raw mut table, instruction_start, safepoint_table_start);
        let _table = rt::guard(&raw mut table);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kStackSlotCount".as_ptr(),
                c"table.stack_slots()".as_ptr(),
                SafepointTableTest_NoTaggedSlots_Test_TestBody_kStackSlotCount_.p(),
                &SafepointTable::stack_slots(&raw const table),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Make sure the decoder can deal with empty entries.
        let entry = SafepointTable::FindEntry(&raw mut table, instruction_start.wrapping_add(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u8_i32(
                &raw mut gtest_ar,
                c"entry.tagged_slots()[0]".as_ptr(),
                c"0".as_ptr(),
                SafepointEntry::tagged_slots(entry).op_index(0),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static SafepointTableTest_NoTaggedSlots_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTableTest_NoTaggedSlots_Test_test_info_() {
    *SafepointTableTest_NoTaggedSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0572);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoTaggedSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    131,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                131,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                131,
            ),
            unique_ptr_0572::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SafepointTableTest_NoTaggedSlots_Test>>(TestFactoryImpl::<
                        SafepointTableTest_NoTaggedSlots_Test,
                    >::internal_new_b9d8f(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTest_NoTaggedSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

pub const SafepointTableTest_NoTaggedSlots_Test_TestBody_kStackSlotCount: i32 = 8;

pub static SafepointTableTest_NoTaggedSlots_Test_TestBody_kStackSlotCount_: rt::Const<i32> =
    rt::Const::new(SafepointTableTest_NoTaggedSlots_Test_TestBody_kStackSlotCount);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Basic_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Basic_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTableTest_Basic_Test),
    pub delete: unsafe fn(*mut SafepointTableTest_Basic_Test),
    pub SetUp: unsafe fn(*mut SafepointTableTest_Basic_Test),
    pub TearDown: unsafe fn(*mut SafepointTableTest_Basic_Test),
    pub TestBody: unsafe fn(*mut SafepointTableTest_Basic_Test),
    pub Setup: unsafe fn(*mut SafepointTableTest_Basic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableTest_Basic_Test_VTABLE: rt::Const<(rt::VTable<SafepointTableTest_Basic_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SafepointTableTest_Basic_Test_vtable {
            destroy: SafepointTableTest_Basic_Test::dtor,
            delete: |p0| unsafe {
                SafepointTableTest_Basic_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SafepointTableTest_Basic_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SafepointTableTest_Basic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTableTest_Basic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, SafepointTableBuilder);
        SafepointTableBuilder::ctor(
            builder,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let _builder = rt::guard(builder);
        rt::local!(assembler, Assembler);
        Assembler::ctor(
            assembler,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _assembler = rt::guard(assembler);
        {
            rt::local!(sp, SafepointTableBuilder_Safepoint);
            SafepointTableBuilder::DefineSafepoint(sp, builder, assembler, 0x12f);
            let _sp = rt::guard(sp);
            SafepointTableBuilder_Safepoint::DefineTaggedStackSlot(sp, 5);
        }
        {
            rt::temp!(t_1, SafepointTableBuilder_Safepoint);
            SafepointTableBuilder::DefineSafepoint(t_1.p(), builder, assembler, 0x143);
            t_1.live();
        }
        // No tagged slots.
        SafepointTableBuilder::Emit(builder, assembler, SafepointTableTest_Basic_Test_TestBody_kStackSlotCount);
        let mut fake_code = AssemblerBase::ReleaseBuffer(assembler as *mut AssemblerBase);
        let _fake_code = rt::guard(&raw mut fake_code);
        let this_2 = fake_code.op_arrow() as *const AssemblerBuffer;
        let instruction_start = ((**(this_2 as *const *const AssemblerBuffer_vtable)).start)(this_2) as usize;
        let safepoint_table_start = instruction_start.wrapping_add((*builder).base.safepoint_table_offset() as usize);
        // Useful for debugging this test.
        let flip_index = SafepointTableTest_Basic_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut table = rt::room!(SafepointTable);
            SafepointTable::ForTest(&raw mut table, instruction_start, safepoint_table_start);
            let _table = rt::guard(&raw mut table);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"kStackSlotCount".as_ptr(),
                    c"table.stack_slots()".as_ptr(),
                    SafepointTableTest_Basic_Test_TestBody_kStackSlotCount_.p(),
                    &SafepointTable::stack_slots(&raw const table),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_3, Message);
                        rt::temp!(t_5, AssertHelper);
                        Message::ctor(t_3.p());
                        let a_4 = t_3.live() as *const Message;
                        AssertHelper::ctor(
                            t_5.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_5.live(), a_4);
                    }
                }
            }
            let entry = SafepointTable::FindEntry(&raw mut table, instruction_start.wrapping_add(0x12f));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"0x12f".as_ptr(),
                    &(*entry).base.pc(),
                    &0x12f,
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_6, Message);
                        rt::temp!(t_8, AssertHelper);
                        Message::ctor(t_6.p());
                        let a_7 = t_6.live() as *const Message;
                        AssertHelper::ctor(
                            t_8.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            200,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_8.live(), a_7);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_i32(
                    &raw mut gtest_ar,
                    c"entry.tagged_slots()[0]".as_ptr(),
                    c"1 << flip_index(5)".as_ptr(),
                    SafepointEntry::tagged_slots(entry).op_index(0),
                    &1i32.wrapping_shl(
                        SafepointTableTest_Basic_Test_TestBody_Lambda::call(&raw const flip_index, 5) as u32
                    ),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            201,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        {
            let mut table = rt::room!(SafepointTable);
            SafepointTable::ForTest(&raw mut table, instruction_start, safepoint_table_start);
            let _table_2 = rt::guard(&raw mut table);
            let entry = SafepointTable::FindEntry(&raw mut table, instruction_start.wrapping_add(0x143));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"0x143".as_ptr(),
                    &(*entry).base.pc(),
                    &0x143,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            207,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_i32(
                    &raw mut gtest_ar,
                    c"entry.tagged_slots()[0]".as_ptr(),
                    c"0".as_ptr(),
                    SafepointEntry::tagged_slots(entry).op_index(0),
                    &0,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            208,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
        }
    }
}

pub static SafepointTableTest_Basic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTableTest_Basic_Test_test_info_() {
    *SafepointTableTest_Basic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7d72);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    159,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                159,
            ),
            unique_ptr_7d72::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SafepointTableTest_Basic_Test>>(TestFactoryImpl::<
                    SafepointTableTest_Basic_Test,
                >::internal_new_54297(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTest_Basic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

pub const SafepointTableTest_Basic_Test_TestBody_kStackSlotCount: i32 = 6;

pub static SafepointTableTest_Basic_Test_TestBody_kStackSlotCount_: rt::Const<i32> =
    rt::Const::new(SafepointTableTest_Basic_Test_TestBody_kStackSlotCount);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Basic_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SafepointTableTest_Basic_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, original_index: i32) -> i32 { (6i32 - 1).wrapping_sub(original_index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Bigger_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Bigger_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTableTest_Bigger_Test),
    pub delete: unsafe fn(*mut SafepointTableTest_Bigger_Test),
    pub SetUp: unsafe fn(*mut SafepointTableTest_Bigger_Test),
    pub TearDown: unsafe fn(*mut SafepointTableTest_Bigger_Test),
    pub TestBody: unsafe fn(*mut SafepointTableTest_Bigger_Test),
    pub Setup: unsafe fn(*mut SafepointTableTest_Bigger_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableTest_Bigger_Test_VTABLE: rt::Const<(rt::VTable<SafepointTableTest_Bigger_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SafepointTableTest_Bigger_Test_vtable {
            destroy: SafepointTableTest_Bigger_Test::dtor,
            delete: |p0| unsafe {
                SafepointTableTest_Bigger_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SafepointTableTest_Bigger_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl SafepointTableTest_Bigger_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTableTest_Bigger_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(builder, SafepointTableBuilder);
        SafepointTableBuilder::ctor(
            builder,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let _builder = rt::guard(builder);
        rt::local!(assembler, Assembler);
        Assembler::ctor(
            assembler,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _assembler = rt::guard(assembler);
        let mut last_updated: i32 = 0;
        let kNoDeopt = SafepointEntryBase::kNoDeoptIndex;
        let kNoTrampoline = SafepointEntryBase::kNoTrampolinePC;
        // Taken from an example somewhere in mjsunit tests that flushed out bugs:
        rt::local!(test_data, [SafepointTableTest_Bigger_Test_TestBody_Data; 15]);
        {
            let mut t_2 = rt::room!([i32; 1]);
            let mut t_3 = rt::room!([i32; 1]);
            let mut t_4 = rt::room!([i32; 2]);
            let mut t_5 = rt::room!([i32; 3]);
            let mut t_6 = rt::room!([i32; 1]);
            let mut t_7 = rt::room!([i32; 2]);
            let mut t_8 = rt::room!([i32; 2]);
            let mut t_9 = rt::room!([i32; 3]);
            let mut t_10 = rt::room!([i32; 2]);
            let mut t_11 = rt::room!([i32; 1]);
            let mut t_12 = rt::room!([i32; 1]);
            let mut t_13 = rt::room!([i32; 2]);
            let mut t_14 = rt::room!([i32; 1]);
            let t_1: [i32; 2] = [8, 13];
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data,
                0xdc,
                3,
                0x6bd,
                initializer_list::<i32> { __begin_: &raw const t_1 as *const i32, __size_: 2 },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(1),
                0x21a,
                4,
                0x6c1,
                initializer_list::<i32> {
                    __begin_: {
                        t_2 = [13];
                        &raw const t_2
                    } as *const i32,
                    __size_: 1,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(2),
                0x2c4,
                5,
                0x6c5,
                initializer_list::<i32> {
                    __begin_: {
                        t_3 = [13];
                        &raw const t_3
                    } as *const i32,
                    __size_: 1,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(3),
                0x2e5,
                kNoDeopt,
                kNoTrampoline,
                initializer_list::<i32> {
                    __begin_: {
                        t_4 = [13, 15];
                        &raw const t_4
                    } as *const i32,
                    __size_: 2,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(4),
                0x304,
                6,
                0x6c9,
                initializer_list::<i32> {
                    __begin_: {
                        t_5 = [13, 14, 15];
                        &raw const t_5
                    } as *const i32,
                    __size_: 3,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(5),
                0x325,
                7,
                0x6cd,
                initializer_list::<i32> {
                    __begin_: {
                        t_6 = [13];
                        &raw const t_6
                    } as *const i32,
                    __size_: 1,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(6),
                0x369,
                8,
                0x6d1,
                initializer_list::<i32> {
                    __begin_: {
                        t_7 = [8, 13];
                        &raw const t_7
                    } as *const i32,
                    __size_: 2,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(7),
                0x3f8,
                kNoDeopt,
                kNoTrampoline,
                initializer_list::<i32> {
                    __begin_: {
                        t_8 = [8, 13];
                        &raw const t_8
                    } as *const i32,
                    __size_: 2,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(8),
                0x44b,
                kNoDeopt,
                kNoTrampoline,
                initializer_list::<i32> {
                    __begin_: {
                        t_9 = [8, 13, 15];
                        &raw const t_9
                    } as *const i32,
                    __size_: 3,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(9),
                0x468,
                9,
                0x6d5,
                initializer_list::<i32> {
                    __begin_: {
                        t_10 = [8, 13];
                        &raw const t_10
                    } as *const i32,
                    __size_: 2,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(10),
                0x490,
                10,
                0x6d9,
                initializer_list::<i32> {
                    __begin_: {
                        t_11 = [13];
                        &raw const t_11
                    } as *const i32,
                    __size_: 1,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(11),
                0x51d,
                kNoDeopt,
                kNoTrampoline,
                initializer_list::<i32> {
                    __begin_: {
                        t_12 = [13];
                        &raw const t_12
                    } as *const i32,
                    __size_: 1,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(12),
                0x585,
                kNoDeopt,
                kNoTrampoline,
                initializer_list::<i32> {
                    __begin_: {
                        t_13 = [13, 14];
                        &raw const t_13
                    } as *const i32,
                    __size_: 2,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(13),
                0x5ba,
                11,
                0x6dd,
                initializer_list::<i32> {
                    __begin_: {
                        t_14 = [13];
                        &raw const t_14
                    } as *const i32,
                    __size_: 1,
                },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
            SafepointTableTest_Bigger_Test_TestBody_Data::ctor(
                (test_data as *mut SafepointTableTest_Bigger_Test_TestBody_Data).add(14),
                0x5df,
                12,
                0x6e1,
                initializer_list::<i32> { __begin_: &[13i32] as *const [i32; 1] as *const i32, __size_: 1 },
                WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ),
            );
        }
        for data in rt::each_in(test_data) {
            {
                rt::local!(sp, SafepointTableBuilder_Safepoint);
                SafepointTableBuilder::DefineSafepoint(sp, builder, assembler, (*data).pc);
                let _sp = rt::guard(sp);
                SafepointTableBuilder_Safepoint::DefineTaggedStackSlots(sp, &raw const (*data).bits);
            }
            if (*data).deopt != kNoDeopt {
                last_updated = SafepointTableBuilder::UpdateDeoptimizationInfo(
                    builder,
                    (*data).pc,
                    (*data).trampoline,
                    last_updated,
                    (*data).deopt,
                );
            }
        }
        SafepointTableBuilder::Emit(builder, assembler, SafepointTableTest_Bigger_Test_TestBody_kStackSlotCount);
        let mut fake_code = AssemblerBase::ReleaseBuffer(assembler as *mut AssemblerBase);
        let _fake_code = rt::guard(&raw mut fake_code);
        let this_15 = fake_code.op_arrow() as *const AssemblerBuffer;
        let instruction_start = ((**(this_15 as *const *const AssemblerBuffer_vtable)).start)(this_15) as usize;
        let safepoint_table_start = instruction_start.wrapping_add((*builder).base.safepoint_table_offset() as usize);
        // Useful for debugging this test.
        let flip_index = SafepointTableTest_Bigger_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"flip_index(kStackSlotCount - 1)".as_ptr(),
                &0,
                &SafepointTableTest_Bigger_Test_TestBody_Lambda::call(&raw const flip_index, 17 - 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kStackSlotCount - 1".as_ptr(),
                c"flip_index(0)".as_ptr(),
                &(17 - 1),
                &SafepointTableTest_Bigger_Test_TestBody_Lambda::call(&raw const flip_index, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        284,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        for data in rt::each_in(test_data) {
            rt::local!(gtest_trace_287, ScopedTrace);
            ScopedTrace::ctor_i32(
                gtest_trace_287,
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                287,
                &raw const (*data).pc,
            );
            let _gtest_trace_287 = rt::guard(gtest_trace_287);
            let mut table = rt::room!(SafepointTable);
            SafepointTable::ForTest(&raw mut table, instruction_start, safepoint_table_start);
            let _table = rt::guard(&raw mut table);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"kStackSlotCount".as_ptr(),
                    c"table.stack_slots()".as_ptr(),
                    SafepointTableTest_Bigger_Test_TestBody_kStackSlotCount_.p(),
                    &SafepointTable::stack_slots(&raw const table),
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_22, Message);
                        rt::temp!(t_24, AssertHelper);
                        Message::ctor(t_22.p());
                        let a_23 = t_22.live() as *const Message;
                        AssertHelper::ctor(
                            t_24.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            290,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            let entry = SafepointTable::FindEntry(&raw mut table, instruction_start.wrapping_add((*data).pc as usize));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"data.pc".as_ptr(),
                    &(*entry).base.pc(),
                    &raw const (*data).pc,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_25, Message);
                        rt::temp!(t_27, AssertHelper);
                        Message::ctor(t_25.p());
                        let a_26 = t_25.live() as *const Message;
                        AssertHelper::ctor(
                            t_27.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            292,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            if (*data).deopt != kNoDeopt {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"entry.deoptimization_index()".as_ptr(),
                        c"data.deopt".as_ptr(),
                        &(*entry).base.deoptimization_index(),
                        &raw const (*data).deopt,
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_28, Message);
                            rt::temp!(t_30, AssertHelper);
                            Message::ctor(t_28.p());
                            let a_29 = t_28.live() as *const Message;
                            AssertHelper::ctor(
                                t_30.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                294,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_30.live(), a_29);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"entry.trampoline_pc()".as_ptr(),
                        c"data.trampoline".as_ptr(),
                        &(*entry).base.trampoline_pc(),
                        &raw const (*data).trampoline,
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_31, Message);
                            rt::temp!(t_33, AssertHelper);
                            Message::ctor(t_31.p());
                            let a_32 = t_31.live() as *const Message;
                            AssertHelper::ctor(
                                t_33.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                295,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_33.live(), a_32);
                        }
                    }
                }
            }
            let mut begin_3 = GrowableBitVector::begin(&raw const (*data).bits);
            let end_3 = GrowableBitVector::end(&raw const (*data).bits);
            while !BitVector_IteratorBase::op_eq(&raw const begin_3.base, &raw const end_3.base) {
                {
                    let bit = BitVector_IteratorBase::op_deref(&raw const begin_3.base);
                    rt::local!(gtest_trace_298, ScopedTrace);
                    ScopedTrace::ctor_i32(
                        gtest_trace_298,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        298,
                        &raw const bit,
                    );
                    let _gtest_trace_298 = rt::guard(gtest_trace_298);
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Contains(
                                SafepointEntry::tagged_slots(entry),
                                SafepointTableTest_Bigger_Test_TestBody_Lambda::call(&raw const flip_index, bit),
                            )),
                            expected_result: true,
                        };
                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_34, Message);
                                rt::temp!(t_37, basic_string<i8>);
                                rt::temp!(t_36, AssertHelper);
                                Message::ctor(t_34.p());
                                let a_35 = t_34.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_36.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                        __size_: 56,
                                        _of: std::marker::PhantomData,
                                    },
                                    299,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_37.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Contains(entry.tagged_slots(), flip_index(bit))".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_37.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_36.live(), a_35);
                            }
                        }
                    }
                }
                BitVector_Iterator_::op_inc(&raw mut begin_3);
            }
        }
        // Test the deduplication logic: when looking for a PC between two safepoints
        // or trampoline, return the preceding safepoint/trampoline.
        let mut fallbacks: [pair<i32, i32>; 8] = [
            /* Right after an existing PC. */ pair::<i32, i32>::__Cr_new_T_T_155_a811d(0xdd, 0xdc),
            /* Right before the next PC. */ pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x2c3, 0x21a),
            /* After the last PC. */ pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x600, 0x5df),
            /* Trampoline. */ pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x6bd, 0xdc),
            /* Between two trampolines. */ pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x6c0, 0xdc),
            /* Next trampoline. */ pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x6c1, 0x21a),
            /* Must rewind past two entries without trampolines. */
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x6dc, 0x490),
            pair::<i32, i32>::__Cr_new_T_T_155_a811d(0x700, 0x5df),
        ]; // Beyond the last trampoline.
        for at_4 in rt::each_in(&raw mut fallbacks) {
            let pair { first: lookup, second: returned } = *at_4;
            let mut table = rt::room!(SafepointTable);
            SafepointTable::ForTest(&raw mut table, instruction_start, safepoint_table_start);
            let _table_2 = rt::guard(&raw mut table);
            let entry = SafepointTable::FindEntry(&raw mut table, instruction_start.wrapping_add(lookup as usize));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"returned".as_ptr(),
                    &(*entry).base.pc(),
                    &raw const returned,
                );
                let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_39, Message);
                        rt::temp!(t_41, AssertHelper);
                        Message::ctor(t_39.p());
                        let a_40 = t_39.live() as *const Message;
                        AssertHelper::ctor(
                            t_41.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            318,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_41.live(), a_40);
                    }
                }
            }
        }
    }
}

pub static SafepointTableTest_Bigger_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTableTest_Bigger_Test_test_info_() {
    *SafepointTableTest_Bigger_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_88fd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Bigger".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    212,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                212,
            ),
            unique_ptr_88fd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SafepointTableTest_Bigger_Test>>(TestFactoryImpl::<
                    SafepointTableTest_Bigger_Test,
                >::internal_new_27974(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTest_Bigger_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

pub const SafepointTableTest_Bigger_Test_TestBody_kStackSlotCount: i32 = 17;

pub static SafepointTableTest_Bigger_Test_TestBody_kStackSlotCount_: rt::Const<i32> =
    rt::Const::new(SafepointTableTest_Bigger_Test_TestBody_kStackSlotCount);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Bigger_Test_TestBody_Data {
    pub pc: i32,
    pub deopt: i32,
    pub trampoline: i32,
    pub bits: GrowableBitVector,
}

impl SafepointTableTest_Bigger_Test_TestBody_Data {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        pc: i32,
        deopt: i32,
        trampoline: i32,
        bit_list: initializer_list<i32>,
        zone: *mut Zone,
    ) {
        (*this).pc = pc;
        (*this).deopt = deopt;
        (*this).trampoline = trampoline;
        GrowableBitVector::ctor(&raw mut (*this).bits);
        for bit in rt::values(bit_list.begin(), bit_list.end()) {
            GrowableBitVector::Add(&raw mut (*this).bits, bit, zone);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_Bigger_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SafepointTableTest_Bigger_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, original_index: i32) -> i32 { (17i32 - 1).wrapping_sub(original_index) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_DecodeSafepointEntry_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_DecodeSafepointEntry_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTableTest_DecodeSafepointEntry_Test),
    pub delete: unsafe fn(*mut SafepointTableTest_DecodeSafepointEntry_Test),
    pub SetUp: unsafe fn(*mut SafepointTableTest_DecodeSafepointEntry_Test),
    pub TearDown: unsafe fn(*mut SafepointTableTest_DecodeSafepointEntry_Test),
    pub TestBody: unsafe fn(*mut SafepointTableTest_DecodeSafepointEntry_Test),
    pub Setup: unsafe fn(*mut SafepointTableTest_DecodeSafepointEntry_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableTest_DecodeSafepointEntry_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTest_DecodeSafepointEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTest_DecodeSafepointEntry_Test_vtable {
        destroy: SafepointTableTest_DecodeSafepointEntry_Test::dtor,
        delete: |p0| unsafe {
            SafepointTableTest_DecodeSafepointEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTableTest_DecodeSafepointEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTableTest_DecodeSafepointEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTableTest_DecodeSafepointEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut safepoint = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::base_New_usize_ecb4d(
            &raw mut safepoint,
            SafepointTableTest_DecodeSafepointEntry_Test_TestBody_kSize,
        );
        let _safepoint = rt::guard(&raw mut safepoint);
        let mut tagged_slots = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::base_New_usize_ecb4d(
            &raw mut tagged_slots,
            SafepointTableTest_DecodeSafepointEntry_Test_TestBody_kSize,
        );
        let _tagged_slots = rt::guard(&raw mut tagged_slots);
        let mut expected_vector = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::base_New_usize_ecb4d(
            &raw mut expected_vector,
            SafepointTableTest_DecodeSafepointEntry_Test_TestBody_kSize,
        );
        let _expected_vector = rt::guard(&raw mut expected_vector);
        let Test = SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda {
            safepoint: &raw mut safepoint,
            expected_vector: &raw mut expected_vector,
            tagged_slots: &raw mut tagged_slots,
        };
        // These tests are not independent! In order to test the updating behavior,
        // the {tagged_slots} vector is passed on from each test to the next.

        // Full encoding, setting three bytes.
        SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            initializer_list::<u8> {
                __begin_: &[6u8, 0b00001111, 0b00111100, 0b11110000] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
            initializer_list::<u8> {
                __begin_: &[0b00001111u8, 0b00111100, 0b11110000] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Zero-byte as input means nothing changes.
        SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            initializer_list::<u8> { __begin_: &[0u8] as *const [u8; 1] as *const u8, __size_: 1 },
            initializer_list::<u8> {
                __begin_: &[0b00001111u8, 0b00111100, 0b11110000] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Compact encoding flipping two bits, no skipped bits.
        SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            initializer_list::<u8> { __begin_: &[0b0_00011_01u8] as *const [u8; 1] as *const u8, __size_: 1 },
            initializer_list::<u8> {
                __begin_: &[0b00001100u8, 0b00111100, 0b11110000] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Compact encoding flipping two bits, with 11 skipped bits (encoded as 4).
        SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            initializer_list::<u8> {
                __begin_: &[0b0_00100_11u8, 0b0_00011_01] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
            initializer_list::<u8> {
                __begin_: &[0b00001100u8, 0b00100100, 0b11110000] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
        // Flipping the same two bits back, but without skipped bits.
        SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            initializer_list::<u8> {
                __begin_: &[0b1_00000_01u8, 0b1_1000000, 1] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
            initializer_list::<u8> {
                __begin_: &[0b00001100u8, 0b00111100, 0b11110000] as *const [u8; 3] as *const u8,
                __size_: 3,
            },
        );
    }
}

pub static SafepointTableTest_DecodeSafepointEntry_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTableTest_DecodeSafepointEntry_Test_test_info_() {
    *SafepointTableTest_DecodeSafepointEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7603);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DecodeSafepointEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                322,
            ),
            unique_ptr_7603::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SafepointTableTest_DecodeSafepointEntry_Test>>(
                    TestFactoryImpl::<SafepointTableTest_DecodeSafepointEntry_Test>::internal_new_b803f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTest_DecodeSafepointEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

/// Bytes. Enough for this test.
pub const SafepointTableTest_DecodeSafepointEntry_Test_TestBody_kSize: usize = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda {
    pub safepoint: *mut UniqueArray<u8>,
    pub expected_vector: *mut UniqueArray<u8>,
    pub tagged_slots: *mut UniqueArray<u8>,
}

impl SafepointTableTest_DecodeSafepointEntry_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, input: initializer_list<u8>, expected: initializer_list<u8>) {
        __Cr_copy_T_T_T_128_ab743::<u8>(input.begin(), input.end(), <UniqueArray<u8>>::data((*this).safepoint));
        // We could zero out the tail of {safepoint}, but we shouldn't need to:
        // the decoder shouldn't read too far.
        // We can't compare against {expected[i]} directly, so write {expected}
        // into {expected_vector}.
        __Cr_copy_T_T_T_128_ab743::<u8>(
            expected.begin(),
            expected.end(),
            <UniqueArray<u8>>::data((*this).expected_vector),
        );
        let mut ptr = <UniqueArray<u8>>::data((*this).safepoint) as *const u8;
        DecodeSafepointEntry_1(&raw mut ptr, (*this).tagged_slots);
        for i in 0..expected.size() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"tagged_slots[i]".as_ptr(),
                    c"expected_vector[i]".as_ptr(),
                    <UniqueArray<u8>>::base_op_index_usize_const_9276d((*this).tagged_slots, i),
                    <UniqueArray<u8>>::base_op_index_usize_const_9276d((*this).expected_vector, i),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            339,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        // In {update_tagged_slots=false} mode, we consume the same number of
        // bytes, but don't touch the output vector.
        let mut no_update = <UniqueArray<u8>>::data((*this).safepoint) as *const u8;
        DecodeSafepointEntry_0(&raw mut no_update, (*this).tagged_slots);
        for i in 0..expected.size() {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"tagged_slots[i]".as_ptr(),
                    c"expected_vector[i]".as_ptr(),
                    <UniqueArray<u8>>::base_op_index_usize_const_9276d((*this).tagged_slots, i),
                    <UniqueArray<u8>>::base_op_index_usize_const_9276d((*this).expected_vector, i),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            347,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_EncodeSafepointEntry_Test {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_EncodeSafepointEntry_Test_vtable {
    pub destroy: unsafe fn(*mut SafepointTableTest_EncodeSafepointEntry_Test),
    pub delete: unsafe fn(*mut SafepointTableTest_EncodeSafepointEntry_Test),
    pub SetUp: unsafe fn(*mut SafepointTableTest_EncodeSafepointEntry_Test),
    pub TearDown: unsafe fn(*mut SafepointTableTest_EncodeSafepointEntry_Test),
    pub TestBody: unsafe fn(*mut SafepointTableTest_EncodeSafepointEntry_Test),
    pub Setup: unsafe fn(*mut SafepointTableTest_EncodeSafepointEntry_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SafepointTableTest_EncodeSafepointEntry_Test_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTest_EncodeSafepointEntry_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTest_EncodeSafepointEntry_Test_vtable {
        destroy: SafepointTableTest_EncodeSafepointEntry_Test::dtor,
        delete: |p0| unsafe {
            SafepointTableTest_EncodeSafepointEntry_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SafepointTableTest_EncodeSafepointEntry_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SafepointTableTest_EncodeSafepointEntry_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const SafepointTableTest_EncodeSafepointEntry_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let Test = SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda { _empty: 0 };
        // Notation: apostrophes separate payload bits from tag bits.
        // One byte xor mask.
        SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            10,
            9,
            1,
            initializer_list::<i32> { __begin_: &[0i32] as *const [i32; 1] as *const i32, __size_: 1 },
            initializer_list::<u8> { __begin_: &[5u8] as *const [u8; 1] as *const u8, __size_: 1 },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            10,
            8,
            1,
            initializer_list::<i32> { __begin_: &[0i32] as *const [i32; 1] as *const i32, __size_: 1 },
            initializer_list::<u8> { __begin_: &[9u8] as *const [u8; 1] as *const u8, __size_: 1 },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            10,
            5,
            3,
            initializer_list::<i32> { __begin_: &[0i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
            initializer_list::<u8> { __begin_: &[0b0_10100_01u8] as *const [u8; 1] as *const u8, __size_: 1 },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        // Two bytes xor mask.
        SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            10,
            0,
            9,
            initializer_list::<i32> { __begin_: &[0i32, 3, 4, 5, 8] as *const [i32; 5] as *const i32, __size_: 5 },
            initializer_list::<u8> {
                __begin_: &[0b1_10010_01u8, 0b0_0010011] as *const [u8; 2] as *const u8,
                __size_: 2,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        // One byte to skip 9 bits (encoded as 2), one byte xor mask.
        SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            10,
            0,
            1,
            initializer_list::<i32> { __begin_: &[0i32] as *const [i32; 1] as *const i32, __size_: 1 },
            initializer_list::<u8> { __begin_: &[0b0_00010_11u8, 5] as *const [u8; 2] as *const u8, __size_: 2 },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        // Two bytes to skip 53 bits (encoded as 46), two bytes xor mask.
        SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda::call(
            &raw const Test,
            60,
            1,
            6,
            initializer_list::<i32> { __begin_: &[0i32, 5] as *const [i32; 2] as *const i32, __size_: 2 },
            initializer_list::<u8> {
                __begin_: &[0b1_01110_11u8, 1, 0b1_00001_01, 1] as *const [u8; 4] as *const u8,
                __size_: 4,
            },
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
    }
}

pub static SafepointTableTest_EncodeSafepointEntry_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SafepointTableTest_EncodeSafepointEntry_Test_test_info_() {
    *SafepointTableTest_EncodeSafepointEntry_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b199);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EncodeSafepointEntry".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    367,
                );
                t_2.live()
            },
            GetTypeId_TestWithZone(),
            SuiteApiResolver_TestWithZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver_TestWithZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                367,
            ),
            unique_ptr_b199::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SafepointTableTest_EncodeSafepointEntry_Test>>(
                    TestFactoryImpl::<SafepointTableTest_EncodeSafepointEntry_Test>::internal_new_38a10(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTest_EncodeSafepointEntry_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl SafepointTableTest_EncodeSafepointEntry_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        stack_slot_count: i32,
        common_prefix: u32,
        bits_length: i32,
        bit_list: initializer_list<i32>,
        result_bytes: initializer_list<u8>,
        zone: *mut Zone,
    ) {
        rt::local!(assembler, Assembler);
        Assembler::ctor(
            assembler,
            &AssemblerOptions {
                record_reloc_info_for_serialization: true,
                enable_root_relative_access: false,
                enable_simulator_code: false,
                isolate_independent_code: false,
                builtin_call_jump_mode: builtin_call_jump_mode::kAbsolute,
                use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                generating_embedded_builtin: false,
                code_range_base: 0,
                collect_win64_unwind_info: false,
                emit_code_comments: FlagValues::code_comments.to_bool(),
                is_wasm: false,
            },
            unique_ptr_AssemblerBuffer::new_157(),
        );
        let _assembler = rt::guard(assembler);
        rt::local!(bits, BitVector);
        BitVector::ctor_i32(bits, bits_length, zone);
        for bit in rt::values(bit_list.begin(), bit_list.end()) {
            BitVector::Add(bits, bit);
        }
        rt::local!(result, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(result, result_bytes);
        let _result = rt::guard(result);
        EncodeSafepointEntry(stack_slot_count, common_prefix, bits, assembler);
        let num_bytes_generated = AssemblerBase::pc_offset(assembler as *const AssemblerBase) as usize;
        let mut output = AssemblerBase::ReleaseBuffer(assembler as *mut AssemblerBase);
        let _output = rt::guard(&raw mut output);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"num_bytes_generated".as_ptr(),
                c"result.size()".as_ptr(),
                &raw const num_bytes_generated,
                &vector_JsType::size(result),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        383,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut i: usize = 0;
        while i < vector_JsType::size(result) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"output->start()[i]".as_ptr(),
                    c"result[i]".as_ptr(),
                    ({
                        let this_4 = output.op_arrow() as *const AssemblerBuffer;
                        ((**(this_4 as *const *const AssemblerBuffer_vtable)).start)(this_4)
                    })
                    .add(i),
                    vector_JsType::op_index(result, i),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            385,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            i += 1;
        }
    }
}
