// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/fuzztest.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::cout;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::string::basic_string;
use crate::src::base::logging::V8_Fatal;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperLT_i32_i32, CmpHelperNE_string_i8_array,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{InRange_i32, VectorOf_InRangeImpl_i32};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImpl_vector_i32_InRangeImpl_i32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    GetRegistration, Registration_NoFixture_fn_204e, Registration_NoFixture_fn_3dd7, Registration_NoFixture_fn_d06d,
    internal_DefaultRegistrationBase_3fa65, internal_DefaultRegistrationBase_47789,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;

// Demo fuzz tests used to probe-test the FuzzTest and Centipede integration
// with Clusterfuzz.

pub unsafe fn ManyConditions(input: *mut vector_i32, failure: i32) {
    let mut i: i32 = 0;
    if vector_i32::size(input) > 4 {
        if *vector_i32::op_index(input, 0) >= 1500 && *vector_i32::op_index(input, 0) <= 2000 {
            i = i.wrapping_add(1);
        }
        if *vector_i32::op_index(input, 1) >= 250 && *vector_i32::op_index(input, 1) <= 500 {
            i = i.wrapping_add(1);
        }
        if *vector_i32::op_index(input, 2) >= 200 && *vector_i32::op_index(input, 2) <= 250 {
            i = i.wrapping_add(1);
        }
        if *vector_i32::op_index(input, 3) >= 150 && *vector_i32::op_index(input, 3) <= 200 {
            i = i.wrapping_add(1);
        }
        if *vector_i32::op_index(input, 4) >= 3 && *vector_i32::op_index(input, 4) <= 20 {
            i = i.wrapping_add(1);
        }
    }
    if i >= 4 {
        match failure {
            0 => {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperLT_i32_i32(&raw mut gtest_ar, c"failure".as_ptr(), c"0".as_ptr(), &raw const failure, &0);
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            c"../../test/unittests/fuzztest.cc".as_ptr(),
                            44,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            1 => {
                V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"Fake fuzz-test check failure".as_ptr()));
            }
            2 => {
                // The message here needs to be different enough from the one above to
                // avoid grouping the resulting test cases.
            }
            3 => {
                // Fake Heap-buffer-overflow.
                let adr = rt::new_at(rt::operator_new(size_of::<i32>()) as *mut i32, 3i32);
                ostream::op_shl_i32(cout.p(), *adr.add(3));
            }
            _ => {}
        }
    }
}

pub static fuzztest_reg___SmokeTest___ManyConditions: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SmokeTest___ManyConditions() {
    _ = {
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_2, Registration_NoFixture_fn_3dd7);
        rt::temp!(t_7, InRangeImpl<i32>);
        rt::temp!(t_6, SequenceContainerOfImpl_vector_i32_InRangeImpl_i32);
        rt::temp!(t_8, InRangeImpl<i32>);
        rt::temp!(t_1, Registration_NoFixture_fn_204e);
        *RegistrationToken::op_assign_b818(&mut RegistrationToken { _empty: 0 }, {
            Registration_NoFixture_fn_3dd7::WithDomains_fd05(
                t_1.p(),
                {
                    GetRegistration::<
                        unsafe fn(*mut vector_i32, i32),
                        internal_DefaultRegistrationBase_3fa65<vector_i32, i32>,
                    >(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(t_3.p(), c"SmokeTest".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_3.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(t_4.p(), c"ManyConditions".as_ptr(), rt::zeroed!(allocator<i8>));
                            t_4.live()
                        },
                        {
                            <basic_string<i8>>::ctor_0(
                                t_5.p(),
                                c"../../test/unittests/fuzztest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_5.live()
                        },
                        64,
                        Some(ManyConditions),
                    );
                    t_2.live()
                },
                {
                    VectorOf_InRangeImpl_i32(t_6.p(), {
                        InRange_i32(t_7.p(), 1, 2000);
                        t_7.live()
                    });
                    t_6.live()
                },
                {
                    InRange_i32(t_8.p(), 0, 3);
                    t_8.live()
                },
            );
            t_1.live()
        })
    };
}

pub unsafe fn SingleString(input: *mut basic_string<i8>) {
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        CmpHelperNE_string_i8_array(
            &raw mut gtest_ar,
            c"input".as_ptr(),
            c"\"V8\"".as_ptr(),
            input,
            c"V8".as_ptr() as *const [i8; 3],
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
                    TestPartResult::kFatalFailure,
                    c"../../test/unittests/fuzztest.cc".as_ptr(),
                    68,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
            return;
        }
    }
}

pub static fuzztest_reg___SmokeTest___SingleString: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg___SmokeTest___SingleString() {
    _ = {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_1, Registration_NoFixture_fn_d06d);
        *RegistrationToken::op_assign_5c21(&mut RegistrationToken { _empty: 0 }, {
            GetRegistration::<unsafe fn(*mut basic_string<i8>), internal_DefaultRegistrationBase_47789<basic_string<i8>>>(
                t_1.p(),
                {
                    <basic_string<i8>>::ctor_0(t_2.p(), c"SmokeTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"SingleString".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                {
                    <basic_string<i8>>::ctor_0(
                        t_4.p(),
                        c"../../test/unittests/fuzztest.cc".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_4.live()
                },
                70,
                Some(SingleString),
            );
            t_1.live()
        })
    };
}
