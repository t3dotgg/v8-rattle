// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/fuzztest.cc

use crate::imports::cout;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalI32VectorDictionaryEntry;
use crate::lib::ostream::basic_ostream;
use crate::lib::string::basic_string;
use crate::lib::vector::VectorI32Allocator;
use crate::src::base::logging::check_with_msg;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_i32, cmp_helper_ne_i8_array,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{in_range, vector_of};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplI32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase_2, DefaultRegistrationBase_4, RegistrationI32VectorDefaultRegistrationBase,
    RegistrationI32VectorRegistrationWithDomainsBase, RegistrationStringDefaultRegistrationBaseNoFixtureI8,
    get_registration,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;

// Demo fuzz tests used to probe-test the FuzzTest and Centipede integration
// with Clusterfuzz.

pub unsafe fn many_conditions(input: *mut VectorI32Allocator, failure: i32) {
    let mut i: i32 = 0;
    if VectorI32Allocator::size(input) > 4 {
        if *VectorI32Allocator::index(input, 0) >= 1500 && *VectorI32Allocator::index(input, 0) <= 2000 {
            i = i.wrapping_add(1);
        }
        if *VectorI32Allocator::index(input, 1) >= 250 && *VectorI32Allocator::index(input, 1) <= 500 {
            i = i.wrapping_add(1);
        }
        if *VectorI32Allocator::index(input, 2) >= 200 && *VectorI32Allocator::index(input, 2) <= 250 {
            i = i.wrapping_add(1);
        }
        if *VectorI32Allocator::index(input, 3) >= 150 && *VectorI32Allocator::index(input, 3) <= 200 {
            i = i.wrapping_add(1);
        }
        if *VectorI32Allocator::index(input, 4) >= 3 && *VectorI32Allocator::index(input, 4) <= 20 {
            i = i.wrapping_add(1);
        }
    }
    if i >= 4 {
        match failure {
            0 => {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_lt_i32(&raw mut gtest_ar, c"failure".as_ptr(), c"0".as_ptr(), &raw const failure, &0);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/fuzztest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                    return;
                }
            }
            1 => {
                check_with_msg!(false, c"Fake fuzz-test check failure");
            }
            2 => {
                // The message here needs to be different enough from the one above to
                // avoid grouping the resulting test cases.
            }
            3 => {
                // Fake Heap-buffer-overflow.
                let adr = rt::new_at(rt::operator_new(size_of::<i32>()) as *mut i32, 3i32);
                basic_ostream::shl_i32(cout.p(), *adr.add(3));
            }
            _ => {}
        }
    }
}

pub static FUZZTEST_REG_SMOKE_TEST_MANY_CONDITIONS: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_smoke_test_many_conditions() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_2, RegistrationI32VectorDefaultRegistrationBase);
        rt::temp!(t_5, InRangeImpl<i32>);
        rt::temp!(t_6, SequenceContainerOfImplI32);
        rt::temp!(t_7, InRangeImpl<i32>);
        rt::temp!(t_8, RegistrationI32VectorRegistrationWithDomainsBase);
        *RegistrationToken::assign_registration_with_domains_base::<
            *mut VectorI32Allocator,
            i32,
            VectorI32Allocator,
            i32,
            i32,
            InRangeImpl<i32>,
        >(&mut RegistrationToken { _empty: 0 }, {
            RegistrationI32VectorDefaultRegistrationBase::with_domains_move_2::<
                SequenceContainerOfImplI32,
                InRangeImpl<i32>,
                VectorI32Allocator,
                i32,
            >(
                t_8.p(),
                {
                    get_registration::<
                        unsafe fn(*mut VectorI32Allocator, i32),
                        DefaultRegistrationBase_4<VectorI32Allocator, i32>,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"SmokeTest".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"ManyConditions".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        64,
                        Some(many_conditions),
                    );
                    t_2.live()
                },
                {
                    vector_of::<
                        i32,
                        InRangeImpl<i32>,
                        VectorI32Allocator,
                        ContainerDictionary<VectorI32Allocator>,
                        OptionalI32VectorDictionaryEntry,
                    >(t_6.p(), {
                        in_range::<i32>(t_5.p(), 1, 2000);
                        t_5.live()
                    });
                    t_6.live()
                },
                {
                    in_range::<i32>(t_7.p(), 0, 3);
                    t_7.live()
                },
            );
            t_8.live()
        })
    };
}

pub unsafe fn single_string(input: *mut basic_string<i8>) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne_i8_array(&raw mut gtest_ar, c"input".as_ptr(), c"\"V8\"".as_ptr(), input, rt::literal(b"V8\0"));
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/fuzztest.cc".as_ptr(),
                    68,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
            return;
        }
    }
}

pub static FUZZTEST_REG_SMOKE_TEST_SINGLE_STRING: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_smoke_test_single_string() {
    _ = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, RegistrationStringDefaultRegistrationBaseNoFixtureI8);
        *RegistrationToken::assign_string(&mut RegistrationToken { _empty: 0 }, {
            get_registration::<unsafe fn(*mut basic_string<i8>), DefaultRegistrationBase_2<basic_string<i8>>>(
                t_4.p(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"SmokeTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"SingleString".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::construct_with_s(
                        t_3.p(),
                        c"../../test/unittests/fuzztest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_3.live()
                },
                70,
                Some(single_string),
            );
            t_4.live()
        })
    };
}
