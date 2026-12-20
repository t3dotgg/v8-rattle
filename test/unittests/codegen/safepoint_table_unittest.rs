// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/codegen/safepoint-table-unittest.cc

use crate::lib::algorithm::copy_3;
use crate::lib::functional::less;
use crate::lib::initializer_list::initializer_list;
use crate::lib::list::list;
use crate::lib::memory::{
    Construct, Delete, UniquePtrSafepointTableTestBasicTest, UniquePtrSafepointTableTestBiggerTest,
    UniquePtrSafepointTableTestCreatePatchTest, UniquePtrSafepointTableTestDecodeSafepointEntryTest,
    UniquePtrSafepointTableTestEncodeSafepointEntryTest, UniquePtrSafepointTableTestNoTaggedSlotsTest, allocator,
    default_delete, make_unique, unique_ptr,
};
use crate::lib::set::SetI32Allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tree::{__tree_const_iterator, __tree_node_2, ne_tree_const_iterator};
use crate::lib::tuple::TupleListList;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::codegen::assembler::{AssemblerBase, AssemblerBuffer, AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::safepoint_table::{
    SafepointEntry, SafepointTable, SafepointTableBuilder, SafepointTableBuilderSafepoint,
    compare_and_create_xor_patch, decode_safepoint_entry_no_update_tagged_slots,
    decode_safepoint_entry_update_tagged_slots, encode_safepoint_entry,
};
use crate::src::codegen::safepoint_table_base::SafepointEntryBase;
use crate::src::codegen::x64::assembler_x64::Assembler;
use crate::src::common::globals::{BITS_PER_BYTE, MAX_UINT32_STATIC};
use crate::src::flags::flags::FlagValues;
use crate::src::utils::bit_vector::{BitVector, BitVectorIterator, GrowableBitVector, IteratorBase};
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::lib::tuple::{TupleI32Set, TupleI32SetAssociativeContainerOfImpl};
use crate::test_::unittests::copies::third_party::fuzztest::src::fuzztest::domain_core::set_of;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_zone;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::fuzztest::src::fuzztest::domain_core::in_range;
use crate::third_party::fuzztest::src::fuzztest::googletest_fixture_adapter::{
    GoogleTestFixtureAdapter, GoogleTestFixtureAdapterVtable,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::AssociativeContainerOfImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::fixture_driver::{PerFuzzTestFixture, PerFuzzTestFixtureVtable};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase2, Registration, RegistrationI32Set, RegistrationWithDomainsBase,
    get_registration_with_fixture,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestCreatePatchTest {
    pub base: TestWithZone,
}

impl SafepointTableTestCreatePatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let size: i32 = 200;
        const { assert!(200 >= size_of::<usize>() * 3 * BITS_PER_BYTE as usize) };
        rt::local!(empty = GrowableBitVector::construct_with_length(0, TestWithZone::zone(this as *mut TestWithZone)));
        rt::local!(u = GrowableBitVector::construct_with_length(size, TestWithZone::zone(this as *mut TestWithZone)));
        rt::local!(v = GrowableBitVector::construct_with_length(size, TestWithZone::zone(this as *mut TestWithZone)));
        rt::local!(w = GrowableBitVector::construct_with_length(size, TestWithZone::zone(this as *mut TestWithZone)));
        GrowableBitVector::add(u, 80, TestWithZone::zone(this as *mut TestWithZone));
        GrowableBitVector::add(v, 80, TestWithZone::zone(this as *mut TestWithZone));
        GrowableBitVector::add(w, 5, TestWithZone::zone(this as *mut TestWithZone));
        let mut common_prefix_bits: u32 = 0;
        let mut patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"kMaxUInt32".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                MAX_UINT32_STATIC.p(),
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<BitVector>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"patch".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                patch,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Difference to empty vector.
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            empty,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"80u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &80,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"patch->length()".as_ptr(),
                &1,
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 0)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        37,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Empty vector's difference to a non-empty vector.
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            u,
            empty,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"80u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &80,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"patch->length()".as_ptr(),
                &1,
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 0)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        43,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Difference 0->1 near the beginning.
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            empty,
            w,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &5,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"patch->length()".as_ptr(),
                &1,
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 0)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        49,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(0)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Difference in the middle of the second word.
        GrowableBitVector::add(v, 81, TestWithZone::zone(this as *mut TestWithZone));
        GrowableBitVector::add(v, 191, TestWithZone::zone(this as *mut TestWithZone));
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"81u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &81,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"192 - 81".as_ptr(),
                c"patch->length()".as_ptr(),
                &(192 - 81),
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 81 - 81)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        57,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(81 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 191 - 81)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        58,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(191 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Now with identical tails and only a small difference in the middle.
        GrowableBitVector::add(v, 83, TestWithZone::zone(this as *mut TestWithZone));
        GrowableBitVector::add(u, 191, TestWithZone::zone(this as *mut TestWithZone));
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"81u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &81,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"3".as_ptr(),
                c"patch->length()".as_ptr(),
                &3,
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 81 - 81)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        66,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(81 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 83 - 81)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        67,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(83 - 81)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Difference 1->0 at the beginning of the second word.
        GrowableBitVector::add(u, 64, TestWithZone::zone(this as *mut TestWithZone));
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &64,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"84 - 64".as_ptr(),
                c"patch->length()".as_ptr(),
                &(84 - 64),
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 64 - 64)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        74,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(64 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 80 - 64)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        75,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(80 - 64)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 81 - 64)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        76,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(81 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 83 - 64)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        77,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(83 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Both contain a very high bit.
        GrowableBitVector::add(u, 1023, TestWithZone::zone(this as *mut TestWithZone));
        GrowableBitVector::add(v, 1023, TestWithZone::zone(this as *mut TestWithZone));
        patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            u,
            v,
            &raw mut common_prefix_bits,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"common_prefix_bits".as_ptr(),
                &64,
                &raw const common_prefix_bits,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"84 - 64".as_ptr(),
                c"patch->length()".as_ptr(),
                &(84 - 64),
                &BitVector::length(patch),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 64 - 64)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        85,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(64 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BitVector::contains(patch, 83 - 64)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                        86,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"patch->Contains(83 - 64)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CreatePatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                17,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                17,
            ),
            UniquePtrSafepointTableTestCreatePatchTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SafepointTableTestCreatePatchTest>,
                    UniquePtrSafepointTableTestCreatePatchTest,
                >(
                    TestFactoryImpl::<SafepointTableTestCreatePatchTest>::new_safepoint_table_test_create_patch_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl SafepointTableTestCreatePatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(SAFEPOINT_TABLE_TEST_CREATE_PATCH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestCreatePatchTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub delete: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub set_up: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub test_body: unsafe fn(*mut SafepointTableTestCreatePatchTest),
    pub setup: unsafe fn(*mut SafepointTableTestCreatePatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_CREATE_PATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestCreatePatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTestCreatePatchTestVtable {
        destroy: SafepointTableTestCreatePatchTest::destroy,
        delete: |p0| unsafe {
            SafepointTableTestCreatePatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTableTestCreatePatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableFuzzTest {
    pub base_fixture: TestWithZone,
    pub base_instantiation_type: PerFuzzTestFixture,
}

impl SafepointTableFuzzTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *((this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture) =
            PerFuzzTestFixture::new();
        Self::construct_base(this, SAFEPOINT_TABLE_FUZZ_TEST_VTT.p() as *const *const rt::Table);
    }

    #[inline]
    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithZone>::construct_base(
            this as *mut GoogleTestFixtureAdapter<TestWithZone>,
            vtt.add(1),
        );
        *(this as *mut *const rt::Table) = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(3);
    }

    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const SafepointTableFuzzTestVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, SAFEPOINT_TABLE_FUZZ_TEST_VTT.p() as *const *const rt::Table);
        PerFuzzTestFixture::destroy(
            (this as *mut u8).add(offset_of!(Self, base_instantiation_type)) as *mut PerFuzzTestFixture
        );
    }

    #[inline]
    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        GoogleTestFixtureAdapter::<TestWithZone>::destroy_base(
            this as *mut GoogleTestFixtureAdapter<TestWithZone>,
            vtt.add(1),
        );
    }
}

rt::forward!(SafepointTableFuzzTest as Construct: construct(this: *mut Self) = Self::construct);
rt::forward!(SafepointTableFuzzTest as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl SafepointTableFuzzTest {
    #[inline]
    pub unsafe fn test_xor_patch(this: *mut Self, bits_a: *const SetI32Allocator, bits_b: *const SetI32Allocator) {
        rt::local!(a = GrowableBitVector::construct());
        let mut begin = SetI32Allocator::begin_2(bits_a);
        let end = SetI32Allocator::end_2(bits_a);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin, end) {
            let mut bit = *__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const begin);
            GrowableBitVector::add(a, bit, TestWithZone::zone(this as *mut TestWithZone));
            __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::inc(&raw mut begin);
        }
        rt::local!(b = GrowableBitVector::construct());
        let mut begin_2 = SetI32Allocator::begin_2(bits_b);
        let end_2 = SetI32Allocator::end_2(bits_b);
        while ne_tree_const_iterator::<i32, __tree_node_2<i32>>(begin_2, end_2) {
            let mut bit = *__tree_const_iterator::<i32, *mut __tree_node_2<i32>>::deref::<i32>(&raw const begin_2);
            GrowableBitVector::add(b, bit, TestWithZone::zone(this as *mut TestWithZone));
            __tree_const_iterator::<i32, *mut __tree_node_2<i32>>::inc(&raw mut begin_2);
        }
        let mut common_prefix_bits: u32 = 0;
        let xor_patch = compare_and_create_xor_patch(
            TestWithZone::zone(this as *mut TestWithZone),
            b,
            a,
            &raw mut common_prefix_bits,
        );
        rt::object!(patched_a = SetI32Allocator::construct_copy_2(bits_a));
        if !xor_patch.is_null() {
            // Apply patch to `patched_a`. That should result in `b`.
            let mut begin_3 = BitVector::begin(xor_patch);
            let end_3 = BitVector::end(xor_patch);
            while !IteratorBase::eq(&raw const begin_3.base, &raw const end_3.base) {
                let mut bit = IteratorBase::deref(&raw const begin_3.base);
                bit = bit.wrapping_add(common_prefix_bits as i32);
                if SetI32Allocator::erase_k(patched_a, &raw const bit) == 0 {
                    SetI32Allocator::insert_copy_i32(patched_a, &raw const bit);
                }
                BitVectorIterator::inc(&raw mut begin_3);
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare_u32(
                    &raw mut gtest_ar,
                    c"kMaxUInt32".as_ptr(),
                    c"common_prefix_bits".as_ptr(),
                    MAX_UINT32_STATIC.p(),
                    &raw const common_prefix_bits,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a_2 = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            110,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a_2);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_3::<SetI32Allocator, i32, less<i32>, __tree_node_2<i32>>(
                &raw mut gtest_ar,
                c"patched_a".as_ptr(),
                c"bits_b".as_ptr(),
                patched_a,
                bits_b,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableFuzzTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableFuzzTest),
    pub delete: unsafe fn(*mut SafepointTableFuzzTest),
    pub set_up: unsafe fn(*mut SafepointTableFuzzTest),
    pub tear_down: unsafe fn(*mut SafepointTableFuzzTest),
    pub test_body: unsafe fn(*mut SafepointTableFuzzTest),
    pub setup: unsafe fn(*mut SafepointTableFuzzTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_FUZZ_TEST_VTABLE: rt::Const<(
    rt::VTableOf<SafepointTableFuzzTestVtable, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SafepointTableFuzzTestVtable {
            destroy: SafepointTableFuzzTest::destroy,
            delete: |p0| unsafe {
                SafepointTableFuzzTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::set_up(p0 as *mut GoogleTestFixtureAdapter<TestWithZone>)
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::tear_down(p0 as *mut GoogleTestFixtureAdapter<TestWithZone>)
            },
            test_body: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::test_body(p0 as *mut GoogleTestFixtureAdapter<TestWithZone>)
            },
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [
            -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
            -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
        ],
        offset_to_top: -(offset_of!(SafepointTableFuzzTest, base_instantiation_type) as isize),
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                SafepointTableFuzzTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SafepointTableFuzzTest, base_instantiation_type))
                        as *mut SafepointTableFuzzTest,
                )
            },
            delete: |p0| unsafe {
                SafepointTableFuzzTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SafepointTableFuzzTest, base_instantiation_type))
                        as *mut SafepointTableFuzzTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SafepointTableFuzzTest, base_instantiation_type)) as *mut rt::c_void
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::set_up(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithZone>
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::tear_down(
                    (p0 as *mut u8).sub(120) as *mut GoogleTestFixtureAdapter<TestWithZone>
                )
            },
        },
    },
));

static SAFEPOINT_TABLE_FUZZ_TEST_VTT_TABLES: rt::Const<(
    rt::VTableOf<GoogleTestFixtureAdapterVtable<TestWithZone>, 1>,
    rt::VTableOf<PerFuzzTestFixtureVtable, 3>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [120],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: GoogleTestFixtureAdapterVtable::<TestWithZone> {
            destroy: GoogleTestFixtureAdapter::<TestWithZone>::destroy,
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: GoogleTestFixtureAdapter::<TestWithZone>::set_up,
            tear_down: GoogleTestFixtureAdapter::<TestWithZone>::tear_down,
            test_body: GoogleTestFixtureAdapter::<TestWithZone>::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },
    rt::VTableOf {
        offsets: [-120, -120, -120],
        offset_to_top: -120,
        type_info: std::ptr::null(),
        slots: PerFuzzTestFixtureVtable {
            destroy: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                )
            },
            delete: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::destroy(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut rt::c_void,
                );
            },
            set_up: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::set_up(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                )
            },
            tear_down: |p0| unsafe {
                GoogleTestFixtureAdapter::<TestWithZone>::tear_down(
                    (p0 as *mut u8).sub(offset_of!(GoogleTestFixtureAdapter<TestWithZone>, base_instantiation_type))
                        as *mut GoogleTestFixtureAdapter<TestWithZone>,
                )
            },
        },
    },
));
pub static SAFEPOINT_TABLE_FUZZ_TEST_VTT: rt::Const<[*const rt::Table; 4]> = rt::Const::new([
    rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTABLE),
    rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTT_TABLES),
    rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTT_TABLES, 1),
    rt::table!(SAFEPOINT_TABLE_FUZZ_TEST_VTABLE, 1),
]);

pub static FUZZTEST_REG_SAFEPOINT_TABLE_FUZZ_TEST_TEST_XOR_PATCH: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_safepoint_table_fuzz_test_test_xor_patch() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_7, string);
        rt::temp!(t_8, string);
        rt::temp!(t_2, RegistrationI32Set);
        rt::temp!(t_4, InRangeImpl<i32>);
        rt::temp!(t_3, AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>);
        rt::temp!(t_6, InRangeImpl<i32>);
        rt::temp!(t_5, AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>);
        rt::temp!(t_9, Registration<SafepointTableFuzzTest, rt::MemberFn, RegistrationWithDomainsBase<TupleI32Set>>);
        *RegistrationToken::assign_i32_set(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32Set::with_domains_move::<
                TupleI32Set,
                AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
                AssociativeContainerOfImpl<SetI32Allocator, InRangeImpl<i32>, i32>,
                TupleListList<list<i32, allocator<i32>>>,
                TupleI32SetAssociativeContainerOfImpl,
            >(
                t_9.p(),
                {
                    get_registration_with_fixture::<
                        SafepointTableFuzzTest,
                        DefaultRegistrationBase2<SetI32Allocator, SetI32Allocator>,
                    >(
                        t_2.p(),
                        {
                            *t.p() = string::with_s(c"SafepointTableFuzzTest".as_ptr(), rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        {
                            *t_7.p() = string::with_s(c"TestXorPatch".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_7.live()
                        },
                        {
                            *t_8.p() = string::with_s(
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_8.live()
                        },
                        117,
                        rt::MemberFn::new(
                            SafepointTableFuzzTest::test_xor_patch
                                as unsafe fn(
                                    *mut SafepointTableFuzzTest,
                                    *const SetI32Allocator,
                                    *const SetI32Allocator,
                                ),
                        ),
                    );
                    t_2.live()
                },
                {
                    set_of(t_3.p(), {
                        in_range::<i32>(t_4.p(), 0, 1 << 16);
                        t_4.live()
                    });
                    t_3.live()
                },
                {
                    set_of(t_5.p(), {
                        in_range::<i32>(t_6.p(), 0, 1 << 16);
                        t_6.live()
                    });
                    t_5.live()
                },
            );
            t_9.live()
        })
    };
}

pub unsafe fn contains(bit_vector: ConstVector<u8>, bit: i32) -> bool {
    let byte_index = (bit / BITS_PER_BYTE) as usize;
    let bit_index = (bit % BITS_PER_BYTE) as usize;
    if byte_index >= bit_vector.size() {
        return false;
    }
    (*bit_vector.index(byte_index) as i32 & 1i32.wrapping_shl(bit_index as u32)) != 0
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestNoTaggedSlotsTest {
    pub base: TestWithZone,
}

impl SafepointTableTestNoTaggedSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(builder = SafepointTableBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        rt::object!(
            assembler = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new()
            )
        );
        // Define a few safepoints, but without any tagged slots. They can all get
        // deduplicated to an empty entry.
        {
            rt::temp!(t, SafepointTableBuilderSafepoint);
            SafepointTableBuilder::define_safepoint(t.p(), builder, assembler, 10);
            t.live();
        }
        {
            rt::temp!(t, SafepointTableBuilderSafepoint);
            SafepointTableBuilder::define_safepoint(t.p(), builder, assembler, 20);
            t.live();
        }
        SafepointTableBuilder::emit(builder, assembler, STACK_SLOT_COUNT);
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, fake_code = AssemblerBase::release_buffer(assembler as *mut AssemblerBase));
        let instruction_start = AssemblerBuffer::start(fake_code.arrow()) as usize;
        let safepoint_table_start = instruction_start.wrapping_add((*builder).base.safepoint_table_offset() as usize);
        let mut table = rt::room!(SafepointTable);
        SafepointTable::for_test(&raw mut table, instruction_start, safepoint_table_start);
        let _table = rt::guard(&raw mut table);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kStackSlotCount".as_ptr(),
                c"table.stack_slots()".as_ptr(),
                STACK_SLOT_COUNT_STATIC.p(),
                &SafepointTable::stack_slots(&raw const table),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Make sure the decoder can deal with empty entries.
        let entry = SafepointTable::find_entry(&raw mut table, instruction_start.wrapping_add(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u8, i32>(
                &raw mut gtest_ar,
                c"entry.tagged_slots()[0]".as_ptr(),
                c"0".as_ptr(),
                SafepointEntry::tagged_slots(entry).index(0),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_no_tagged_slots_test_test_info() {
    *SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NoTaggedSlots".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 131)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), 131), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), 131), UniquePtrSafepointTableTestNoTaggedSlotsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SafepointTableTestNoTaggedSlotsTest>, UniquePtrSafepointTableTestNoTaggedSlotsTest>(TestFactoryImpl::<SafepointTableTestNoTaggedSlotsTest>::new_safepoint_table_test_no_tagged_slots_test())).0) as *mut TestFactoryBase)
    };
}

pub const STACK_SLOT_COUNT: i32 = 8;

pub static STACK_SLOT_COUNT_STATIC: rt::Const<i32> = rt::Const::new(STACK_SLOT_COUNT);

impl SafepointTableTestNoTaggedSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestNoTaggedSlotsTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub delete: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub set_up: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub test_body: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest),
    pub setup: unsafe fn(*mut SafepointTableTestNoTaggedSlotsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_NO_TAGGED_SLOTS_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestNoTaggedSlotsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTestNoTaggedSlotsTestVtable {
        destroy: SafepointTableTestNoTaggedSlotsTest::destroy,
        delete: |p0| unsafe {
            SafepointTableTestNoTaggedSlotsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTableTestNoTaggedSlotsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBasicTest {
    pub base: TestWithZone,
}

impl SafepointTableTestBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(builder = SafepointTableBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        rt::object!(
            assembler = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new()
            )
        );
        {
            rt::object!(
                SafepointTableBuilderSafepoint,
                sp = SafepointTableBuilder::define_safepoint(builder, assembler, 0x12f)
            );
            SafepointTableBuilderSafepoint::define_tagged_stack_slot(sp, 5);
        }
        {
            rt::temp!(t, SafepointTableBuilderSafepoint);
            SafepointTableBuilder::define_safepoint(t.p(), builder, assembler, 0x143);
            t.live();
        }
        // No tagged slots.
        SafepointTableBuilder::emit(builder, assembler, TEST_BODY_STACK_SLOT_COUNT);
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, fake_code = AssemblerBase::release_buffer(assembler as *mut AssemblerBase));
        let instruction_start = AssemblerBuffer::start(fake_code.arrow()) as usize;
        let safepoint_table_start = instruction_start.wrapping_add((*builder).base.safepoint_table_offset() as usize);
        // Useful for debugging this test.
        let flip_index = move |original_index: i32| (6i32 - 1).wrapping_sub(original_index);
        {
            let mut table = rt::room!(SafepointTable);
            SafepointTable::for_test(&raw mut table, instruction_start, safepoint_table_start);
            let _table = rt::guard(&raw mut table);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"kStackSlotCount".as_ptr(),
                    c"table.stack_slots()".as_ptr(),
                    TEST_BODY_STACK_SLOT_COUNT_STATIC.p(),
                    &SafepointTable::stack_slots(&raw const table),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            198,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let entry = SafepointTable::find_entry(&raw mut table, instruction_start.wrapping_add(0x12f));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"0x12f".as_ptr(),
                    &(*entry).base.pc(),
                    &0x12f,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            200,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, i32>(
                    &raw mut gtest_ar,
                    c"entry.tagged_slots()[0]".as_ptr(),
                    c"1 << flip_index(5)".as_ptr(),
                    SafepointEntry::tagged_slots(entry).index(0),
                    &1i32.wrapping_shl(flip_index(5) as u32),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            201,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut table = rt::room!(SafepointTable);
            SafepointTable::for_test(&raw mut table, instruction_start, safepoint_table_start);
            let _table = rt::guard(&raw mut table);
            let entry = SafepointTable::find_entry(&raw mut table, instruction_start.wrapping_add(0x143));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"0x143".as_ptr(),
                    &(*entry).base.pc(),
                    &0x143,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            207,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u8, i32>(
                    &raw mut gtest_ar,
                    c"entry.tagged_slots()[0]".as_ptr(),
                    c"0".as_ptr(),
                    SafepointEntry::tagged_slots(entry).index(0),
                    &0,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            208,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static SAFEPOINT_TABLE_TEST_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_basic_test_test_info() {
    *SAFEPOINT_TABLE_TEST_BASIC_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Basic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                159,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                159,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                159,
            ),
            UniquePtrSafepointTableTestBasicTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SafepointTableTestBasicTest>,
                    UniquePtrSafepointTableTestBasicTest,
                >(
                    TestFactoryImpl::<SafepointTableTestBasicTest>::new_safepoint_table_test_basic_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_STACK_SLOT_COUNT: i32 = 6;

pub static TEST_BODY_STACK_SLOT_COUNT_STATIC: rt::Const<i32> = rt::Const::new(TEST_BODY_STACK_SLOT_COUNT);

impl SafepointTableTestBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(SAFEPOINT_TABLE_TEST_BASIC_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBasicTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestBasicTest),
    pub delete: unsafe fn(*mut SafepointTableTestBasicTest),
    pub set_up: unsafe fn(*mut SafepointTableTestBasicTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestBasicTest),
    pub test_body: unsafe fn(*mut SafepointTableTestBasicTest),
    pub setup: unsafe fn(*mut SafepointTableTestBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_BASIC_TEST_VTABLE: rt::Const<(rt::VTable<SafepointTableTestBasicTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SafepointTableTestBasicTestVtable {
            destroy: SafepointTableTestBasicTest::destroy,
            delete: |p0| unsafe {
                SafepointTableTestBasicTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SafepointTableTestBasicTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBiggerTest {
    pub base: TestWithZone,
}

impl SafepointTableTestBiggerTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(builder = SafepointTableBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        rt::object!(
            assembler = Assembler::construct(
                &AssemblerOptions {
                    record_reloc_info_for_serialization: true,
                    enable_root_relative_access: false,
                    enable_simulator_code: false,
                    isolate_independent_code: false,
                    builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                    use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                    generating_embedded_builtin: false,
                    code_range_base: 0,
                    collect_win64_unwind_info: false,
                    emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                    is_wasm: false
                },
                unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new()
            )
        );
        let mut last_updated: i32 = 0;
        let no_deopt = SafepointEntryBase::NO_DEOPT_INDEX;
        let no_trampoline = SafepointEntryBase::NO_TRAMPOLINE_PC;
        // Taken from an example somewhere in mjsunit tests that flushed out bugs:
        rt::local!(test_data, [SafepointTableTestBiggerTestTestBodyData; 15]);
        {
            let mut t = rt::room!([i32; 1]);
            let mut t_2 = rt::room!([i32; 1]);
            let mut t_3 = rt::room!([i32; 2]);
            let mut t_4 = rt::room!([i32; 3]);
            let mut t_5 = rt::room!([i32; 1]);
            let mut t_6 = rt::room!([i32; 2]);
            let mut t_7 = rt::room!([i32; 2]);
            let mut t_8 = rt::room!([i32; 3]);
            let mut t_9 = rt::room!([i32; 2]);
            let mut t_10 = rt::room!([i32; 1]);
            let mut t_11 = rt::room!([i32; 1]);
            let mut t_12 = rt::room!([i32; 2]);
            let mut t_13 = rt::room!([i32; 1]);
            let t_14: [i32; 2] = [8, 13];
            SafepointTableTestBiggerTestTestBodyData::construct(
                test_data as *mut SafepointTableTestBiggerTestTestBodyData,
                0xdc,
                3,
                0x6bd,
                initializer_list::<i32>::of(&raw const t_14),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(1),
                0x21a,
                4,
                0x6c1,
                initializer_list::<i32>::of({
                    t = [13];
                    &raw const t
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(2),
                0x2c4,
                5,
                0x6c5,
                initializer_list::<i32>::of({
                    t_2 = [13];
                    &raw const t_2
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(3),
                0x2e5,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_3 = [13, 15];
                    &raw const t_3
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(4),
                0x304,
                6,
                0x6c9,
                initializer_list::<i32>::of({
                    t_4 = [13, 14, 15];
                    &raw const t_4
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(5),
                0x325,
                7,
                0x6cd,
                initializer_list::<i32>::of({
                    t_5 = [13];
                    &raw const t_5
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(6),
                0x369,
                8,
                0x6d1,
                initializer_list::<i32>::of({
                    t_6 = [8, 13];
                    &raw const t_6
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(7),
                0x3f8,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_7 = [8, 13];
                    &raw const t_7
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(8),
                0x44b,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_8 = [8, 13, 15];
                    &raw const t_8
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(9),
                0x468,
                9,
                0x6d5,
                initializer_list::<i32>::of({
                    t_9 = [8, 13];
                    &raw const t_9
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(10),
                0x490,
                10,
                0x6d9,
                initializer_list::<i32>::of({
                    t_10 = [13];
                    &raw const t_10
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(11),
                0x51d,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_11 = [13];
                    &raw const t_11
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(12),
                0x585,
                no_deopt,
                no_trampoline,
                initializer_list::<i32>::of({
                    t_12 = [13, 14];
                    &raw const t_12
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(13),
                0x5ba,
                11,
                0x6dd,
                initializer_list::<i32>::of({
                    t_13 = [13];
                    &raw const t_13
                }),
                TestWithZone::zone(this as *mut TestWithZone),
            );
            SafepointTableTestBiggerTestTestBodyData::construct(
                (test_data as *mut SafepointTableTestBiggerTestTestBodyData).add(14),
                0x5df,
                12,
                0x6e1,
                initializer_list::<i32>::of(&[13]),
                TestWithZone::zone(this as *mut TestWithZone),
            );
        }
        for data in rt::each_in(test_data) {
            {
                rt::object!(
                    SafepointTableBuilderSafepoint,
                    sp = SafepointTableBuilder::define_safepoint(builder, assembler, (*data).pc)
                );
                SafepointTableBuilderSafepoint::define_tagged_stack_slots(sp, &raw const (*data).bits);
            }
            if (*data).deopt != no_deopt {
                last_updated = SafepointTableBuilder::update_deoptimization_info(
                    builder,
                    (*data).pc,
                    (*data).trampoline,
                    last_updated,
                    (*data).deopt,
                );
            }
        }
        SafepointTableBuilder::emit(builder, assembler, SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT);
        rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, fake_code = AssemblerBase::release_buffer(assembler as *mut AssemblerBase));
        let instruction_start = AssemblerBuffer::start(fake_code.arrow()) as usize;
        let safepoint_table_start = instruction_start.wrapping_add((*builder).base.safepoint_table_offset() as usize);
        // Useful for debugging this test.
        let flip_index = move |original_index: i32| (17i32 - 1).wrapping_sub(original_index);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"flip_index(kStackSlotCount - 1)".as_ptr(),
                &0,
                &flip_index(17 - 1),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kStackSlotCount - 1".as_ptr(),
                c"flip_index(0)".as_ptr(),
                &(17 - 1),
                &flip_index(0),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                        284,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        for data in rt::each_in(test_data) {
            rt::object!(
                gtest_trace = ScopedTrace::construct_i32(
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                    287,
                    &raw const (*data).pc
                )
            );
            let mut table = rt::room!(SafepointTable);
            SafepointTable::for_test(&raw mut table, instruction_start, safepoint_table_start);
            let _table = rt::guard(&raw mut table);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"kStackSlotCount".as_ptr(),
                    c"table.stack_slots()".as_ptr(),
                    SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT_STATIC.p(),
                    &SafepointTable::stack_slots(&raw const table),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            290,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let entry = SafepointTable::find_entry(&raw mut table, instruction_start.wrapping_add((*data).pc as usize));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"data.pc".as_ptr(),
                    &(*entry).base.pc(),
                    &raw const (*data).pc,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            292,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            if (*data).deopt != no_deopt {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"entry.deoptimization_index()".as_ptr(),
                        c"data.deopt".as_ptr(),
                        &(*entry).base.deoptimization_index(),
                        &raw const (*data).deopt,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                294,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"entry.trampoline_pc()".as_ptr(),
                        c"data.trampoline".as_ptr(),
                        &(*entry).base.trampoline_pc(),
                        &raw const (*data).trampoline,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                295,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            let mut begin = GrowableBitVector::begin(&raw const (*data).bits);
            let end = GrowableBitVector::end(&raw const (*data).bits);
            while !IteratorBase::eq(&raw const begin.base, &raw const end.base) {
                {
                    let bit = IteratorBase::deref(&raw const begin.base);
                    rt::object!(
                        gtest_trace_2 = ScopedTrace::construct_i32(
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            298,
                            &raw const bit
                        )
                    );
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(contains(
                                    SafepointEntry::tagged_slots(entry),
                                    flip_index(bit)
                                )),
                                expected_result: true
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, string);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    string_view::of(c"../../test/unittests/codegen/safepoint-table-unittest.cc"),
                                    299,
                                    string::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Contains(entry.tagged_slots(), flip_index(bit))".as_ptr(),
                                            c"false".as_ptr(),
                                            c"true".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
                BitVectorIterator::inc(&raw mut begin);
            }
        }
        // Test the deduplication logic: when looking for a PC between two safepoints
        // or trampoline, return the preceding safepoint/trampoline.
        let mut fallbacks: [pair<i32, i32>; 8] = [
            /* Right after an existing PC. */ pair::<i32, i32>::with_u1(0xdd, 0xdc),
            /* Right before the next PC. */ pair::<i32, i32>::with_u1(0x2c3, 0x21a),
            /* After the last PC. */ pair::<i32, i32>::with_u1(0x600, 0x5df),
            /* Trampoline. */ pair::<i32, i32>::with_u1(0x6bd, 0xdc),
            /* Between two trampolines. */ pair::<i32, i32>::with_u1(0x6c0, 0xdc),
            /* Next trampoline. */ pair::<i32, i32>::with_u1(0x6c1, 0x21a),
            /* Must rewind past two entries without trampolines. */ pair::<i32, i32>::with_u1(0x6dc, 0x490),
            pair::<i32, i32>::with_u1(0x700, 0x5df),
        ]; // Beyond the last trampoline.
        for at_4 in rt::each_in(&raw mut fallbacks) {
            let pair { first: lookup, second: returned } = *at_4;
            let mut table = rt::room!(SafepointTable);
            SafepointTable::for_test(&raw mut table, instruction_start, safepoint_table_start);
            let _table = rt::guard(&raw mut table);
            let entry = SafepointTable::find_entry(&raw mut table, instruction_start.wrapping_add(lookup as usize));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"entry.pc()".as_ptr(),
                    c"returned".as_ptr(),
                    &(*entry).base.pc(),
                    &raw const returned,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t_2.p());
                        let a = t_2.live() as *const Message;
                        AssertHelper::construct(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            318,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_bigger_test_test_info() {
    *SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Bigger".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                212,
            ))
            .0,
            get_type_id_test_with_zone(),
            SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                212,
            ),
            SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                212,
            ),
            UniquePtrSafepointTableTestBiggerTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<SafepointTableTestBiggerTest>,
                    UniquePtrSafepointTableTestBiggerTest,
                >(
                    TestFactoryImpl::<SafepointTableTestBiggerTest>::new_safepoint_table_test_bigger_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub const SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT: i32 = 17;

pub static SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT_STATIC: rt::Const<i32> =
    rt::Const::new(SAFEPOINT_TABLE_TEST_BIGGER_TEST_TEST_BODY_STACK_SLOT_COUNT);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBiggerTestTestBodyData {
    pub pc: i32,
    pub deopt: i32,
    pub trampoline: i32,
    pub bits: GrowableBitVector,
}

impl SafepointTableTestBiggerTestTestBodyData {
    #[inline]
    pub unsafe fn construct(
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
        GrowableBitVector::construct(&raw mut (*this).bits);
        for bit in rt::values(bit_list.begin(), bit_list.end()) {
            GrowableBitVector::add(&raw mut (*this).bits, bit, zone);
        }
    }
}

impl SafepointTableTestBiggerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(SAFEPOINT_TABLE_TEST_BIGGER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestBiggerTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub delete: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub set_up: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub test_body: unsafe fn(*mut SafepointTableTestBiggerTest),
    pub setup: unsafe fn(*mut SafepointTableTestBiggerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_BIGGER_TEST_VTABLE: rt::Const<(rt::VTable<SafepointTableTestBiggerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SafepointTableTestBiggerTestVtable {
            destroy: SafepointTableTestBiggerTest::destroy,
            delete: |p0| unsafe {
                SafepointTableTestBiggerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SafepointTableTestBiggerTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestDecodeSafepointEntryTest {
    pub base: TestWithZone,
}

impl SafepointTableTestDecodeSafepointEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut safepoint = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut safepoint, TEST_BODY_SIZE);
        let _safepoint = rt::guard(&raw mut safepoint);
        let mut tagged_slots = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut tagged_slots, TEST_BODY_SIZE);
        let _tagged_slots = rt::guard(&raw mut tagged_slots);
        let mut expected_vector = rt::room!(UniqueArray<u8>);
        <UniqueArray<u8>>::make(&raw mut expected_vector, TEST_BODY_SIZE);
        let _expected_vector = rt::guard(&raw mut expected_vector);
        let safepoint = &raw mut safepoint;
        let expected_vector = &raw mut expected_vector;
        let tagged_slots = &raw mut tagged_slots;
        let test = move |input: initializer_list<u8>, expected: initializer_list<u8>| {
            copy_3::<*const u8, u8>(input.begin(), input.end(), <UniqueArray<u8>>::data(safepoint));
            // We could zero out the tail of {safepoint}, but we shouldn't need to:
            // the decoder shouldn't read too far.
            // We can't compare against {expected[i]} directly, so write {expected}
            // into {expected_vector}.
            copy_3::<*const u8, u8>(expected.begin(), expected.end(), <UniqueArray<u8>>::data(expected_vector));
            let mut ptr = <UniqueArray<u8>>::data(safepoint) as *const u8;
            decode_safepoint_entry_update_tagged_slots(&raw mut ptr, tagged_slots);
            for i in 0..expected.size() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u8, u8>(
                        &raw mut gtest_ar,
                        c"tagged_slots[i]".as_ptr(),
                        c"expected_vector[i]".as_ptr(),
                        <UniqueArray<u8>>::index(tagged_slots, i),
                        <UniqueArray<u8>>::index(expected_vector, i),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                339,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            // In {update_tagged_slots=false} mode, we consume the same number of
            // bytes, but don't touch the output vector.
            let mut no_update = <UniqueArray<u8>>::data(safepoint) as *const u8;
            decode_safepoint_entry_no_update_tagged_slots(&raw mut no_update, tagged_slots);
            for i in 0..expected.size() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u8, u8>(
                        &raw mut gtest_ar,
                        c"tagged_slots[i]".as_ptr(),
                        c"expected_vector[i]".as_ptr(),
                        <UniqueArray<u8>>::index(tagged_slots, i),
                        <UniqueArray<u8>>::index(expected_vector, i),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                347,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
        };
        // These tests are not independent! In order to test the updating behavior,
        // the {tagged_slots} vector is passed on from each test to the next.

        // Full encoding, setting three bytes.
        test(
            initializer_list::<u8>::of(&[6, 0b00001111, 0b00111100, 0b11110000]),
            initializer_list::<u8>::of(&[0b00001111, 0b00111100, 0b11110000]),
        );
        // Zero-byte as input means nothing changes.
        test(initializer_list::<u8>::of(&[0]), initializer_list::<u8>::of(&[0b00001111, 0b00111100, 0b11110000]));
        // Compact encoding flipping two bits, no skipped bits.
        test(
            initializer_list::<u8>::of(&[0b0_00011_01]),
            initializer_list::<u8>::of(&[0b00001100, 0b00111100, 0b11110000]),
        );
        // Compact encoding flipping two bits, with 11 skipped bits (encoded as 4).
        test(
            initializer_list::<u8>::of(&[0b0_00100_11, 0b0_00011_01]),
            initializer_list::<u8>::of(&[0b00001100, 0b00100100, 0b11110000]),
        );
        // Flipping the same two bits back, but without skipped bits.
        test(
            initializer_list::<u8>::of(&[0b1_00000_01, 0b1_1000000, 1]),
            initializer_list::<u8>::of(&[0b00001100, 0b00111100, 0b11110000]),
        );
    }
}

pub static SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_decode_safepoint_entry_test_test_info() {
    *SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DecodeSafepointEntry".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 322)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), 322), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), 322), UniquePtrSafepointTableTestDecodeSafepointEntryTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SafepointTableTestDecodeSafepointEntryTest>, UniquePtrSafepointTableTestDecodeSafepointEntryTest>(TestFactoryImpl::<SafepointTableTestDecodeSafepointEntryTest>::new_safepoint_table_test_decode_safepoint_entry_test())).0) as *mut TestFactoryBase)
    };
}

/// Bytes. Enough for this test.
pub const TEST_BODY_SIZE: usize = 16;

impl SafepointTableTestDecodeSafepointEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestDecodeSafepointEntryTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub delete: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub set_up: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub test_body: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest),
    pub setup: unsafe fn(*mut SafepointTableTestDecodeSafepointEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_DECODE_SAFEPOINT_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestDecodeSafepointEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTestDecodeSafepointEntryTestVtable {
        destroy: SafepointTableTestDecodeSafepointEntryTest::destroy,
        delete: |p0| unsafe {
            SafepointTableTestDecodeSafepointEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTableTestDecodeSafepointEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestEncodeSafepointEntryTest {
    pub base: TestWithZone,
}

impl SafepointTableTestEncodeSafepointEntryTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test = |stack_slot_count: i32,
                    common_prefix: u32,
                    bits_length: i32,
                    bit_list: initializer_list<i32>,
                    result_bytes: initializer_list<u8>,
                    zone: *mut Zone| {
            rt::object!(
                assembler = Assembler::construct(
                    &AssemblerOptions {
                        record_reloc_info_for_serialization: true,
                        enable_root_relative_access: false,
                        enable_simulator_code: false,
                        isolate_independent_code: false,
                        builtin_call_jump_mode: BuiltinCallJumpMode::Absolute,
                        use_pc_relative_calls_and_jumps_for_mksnapshot: false,
                        generating_embedded_builtin: false,
                        code_range_base: 0,
                        collect_win64_unwind_info: false,
                        emit_code_comments: FlagValues::CODE_COMMENTS.to_bool(),
                        is_wasm: false
                    },
                    unique_ptr::<AssemblerBuffer, default_delete<AssemblerBuffer>>::new()
                )
            );
            rt::local!(bits = BitVector::construct_with_length(bits_length, zone));
            for bit in rt::values(bit_list.begin(), bit_list.end()) {
                BitVector::add(bits, bit);
            }
            rt::scoped!(vector<u8, allocator<u8>>, result = vector::<u8, allocator<u8>>::from_initializer_list_initializer_list(result_bytes));
            encode_safepoint_entry(stack_slot_count, common_prefix, bits, assembler);
            let num_bytes_generated = AssemblerBase::pc_offset(assembler as *const AssemblerBase) as usize;
            rt::scoped!(unique_ptr<AssemblerBuffer, default_delete<AssemblerBuffer>>, output = AssemblerBase::release_buffer(assembler as *mut AssemblerBase));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"num_bytes_generated".as_ptr(),
                    c"result.size()".as_ptr(),
                    &raw const num_bytes_generated,
                    &vector::<u8, allocator<u8>>::size(&raw const result),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                            383,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut i: usize = 0;
            while i < vector::<u8, allocator<u8>>::size(&raw const result) {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<u8, u8>(
                        &raw mut gtest_ar,
                        c"output->start()[i]".as_ptr(),
                        c"result[i]".as_ptr(),
                        AssemblerBuffer::start(output.arrow()).add(i),
                        vector::<u8, allocator<u8>>::index_mut(&raw mut result, i),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(),
                                385,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                i += 1;
            }
        };
        // Notation: apostrophes separate payload bits from tag bits.
        // One byte xor mask.
        test(
            10,
            9,
            1,
            initializer_list::<i32>::of(&[0]),
            initializer_list::<u8>::of(&[5]),
            TestWithZone::zone(this as *mut TestWithZone),
        );
        test(
            10,
            8,
            1,
            initializer_list::<i32>::of(&[0]),
            initializer_list::<u8>::of(&[9]),
            TestWithZone::zone(this as *mut TestWithZone),
        );
        test(
            10,
            5,
            3,
            initializer_list::<i32>::of(&[0, 2]),
            initializer_list::<u8>::of(&[0b0_10100_01]),
            TestWithZone::zone(this as *mut TestWithZone),
        );
        // Two bytes xor mask.
        test(
            10,
            0,
            9,
            initializer_list::<i32>::of(&[0, 3, 4, 5, 8]),
            initializer_list::<u8>::of(&[0b1_10010_01, 0b0_0010011]),
            TestWithZone::zone(this as *mut TestWithZone),
        );
        // One byte to skip 9 bits (encoded as 2), one byte xor mask.
        test(
            10,
            0,
            1,
            initializer_list::<i32>::of(&[0]),
            initializer_list::<u8>::of(&[0b0_00010_11, 5]),
            TestWithZone::zone(this as *mut TestWithZone),
        );
        // Two bytes to skip 53 bits (encoded as 46), two bytes xor mask.
        test(
            60,
            1,
            6,
            initializer_list::<i32>::of(&[0, 5]),
            initializer_list::<u8>::of(&[0b1_01110_11, 1, 0b1_00001_01, 1]),
            TestWithZone::zone(this as *mut TestWithZone),
        );
    }
}

pub static SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_safepoint_table_test_encode_safepoint_entry_test_test_info() {
    *SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"SafepointTableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"EncodeSafepointEntry".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 367)).0, get_type_id_test_with_zone(), SuiteApiResolver::<TestWithZone>::get_set_up_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), 367), SuiteApiResolver::<TestWithZone>::get_tear_down_case_or_suite(c"../../test/unittests/codegen/safepoint-table-unittest.cc".as_ptr(), 367), UniquePtrSafepointTableTestEncodeSafepointEntryTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<SafepointTableTestEncodeSafepointEntryTest>, UniquePtrSafepointTableTestEncodeSafepointEntryTest>(TestFactoryImpl::<SafepointTableTestEncodeSafepointEntryTest>::new_safepoint_table_test_encode_safepoint_entry_test())).0) as *mut TestFactoryBase)
    };
}

impl SafepointTableTestEncodeSafepointEntryTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SafepointTableTestEncodeSafepointEntryTestVtable {
    pub destroy: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub delete: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub set_up: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub tear_down: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub test_body: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest),
    pub setup: unsafe fn(*mut SafepointTableTestEncodeSafepointEntryTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static SAFEPOINT_TABLE_TEST_ENCODE_SAFEPOINT_ENTRY_TEST_VTABLE: rt::Const<(
    rt::VTable<SafepointTableTestEncodeSafepointEntryTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SafepointTableTestEncodeSafepointEntryTestVtable {
        destroy: SafepointTableTestEncodeSafepointEntryTest::destroy,
        delete: |p0| unsafe {
            SafepointTableTestEncodeSafepointEntryTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: SafepointTableTestEncodeSafepointEntryTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
