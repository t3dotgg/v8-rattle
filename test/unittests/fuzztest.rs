// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/fuzztest.cc

use crate::imports::cout;
use crate::lib::memory::allocator;
use crate::lib::optional::OptionalI32VectorDictionaryEntry;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::check_with_msg;
use crate::test_::unittests::copies::lib::tuple::{TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_lt_i32, cmp_helper_ne_i8_array,
};
use crate::third_party::fuzztest::src::fuzztest::domain_core::{in_range, vector_of};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::SequenceContainerOfImplI32;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::{
    DefaultRegistrationBase1, DefaultRegistrationBaseI32, NoFixture, RegistrationDefaultRegistrationBase,
    RegistrationI32VectorDefaultRegistrationBase, RegistrationI32VectorRegistrationWithDomainsBase, get_registration,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::RegistrationToken;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::ContainerDictionary;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use rt::{Place as _, Ptr, Text as _};

// Demo fuzz tests used to probe-test the FuzzTest and Centipede integration
// with Clusterfuzz.

pub unsafe fn many_conditions(input: Ptr<vector<i32, allocator<i32>>>, failure: i32) {
    let mut i: i32 = 0;
    if input.size() > 4 {
        if *input.index_mut(0) >= 1500 && *input.index_mut(0) <= 2000 {
            i = i.wrapping_add(1);
        }
        if *input.index_mut(1) >= 250 && *input.index_mut(1) <= 500 {
            i = i.wrapping_add(1);
        }
        if *input.index_mut(2) >= 200 && *input.index_mut(2) <= 250 {
            i = i.wrapping_add(1);
        }
        if *input.index_mut(3) >= 150 && *input.index_mut(3) <= 200 {
            i = i.wrapping_add(1);
        }
        if *input.index_mut(4) >= 3 && *input.index_mut(4) <= 20 {
            i = i.wrapping_add(1);
        }
    }
    if i >= 4 {
        match failure {
            0 => {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_lt_i32(c"failure".p(), c"0".p(), failure.p(), Ptr::to(&mut 0)));
                if !gtest_ar.to_bool() {
                    {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/fuzztest.cc".p(),
                                44,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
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
                rt::dcheck!(false);
            }
            3 => {
                // Fake Heap-buffer-overflow.
                let adr = rt::new_at(rt::operator_new(size_of::<i32>()).cast::<i32>(), 3i32);
                cout.p().shl_i32(*adr.add(3));
            }
            _ => {}
        }
    }
}

pub unsafe fn many_conditions_plain(p0: *mut vector<i32, allocator<i32>>, p1: i32) { many_conditions(Ptr::new(p0), p1) }

pub static FUZZTEST_REG_SMOKE_TEST_MANY_CONDITIONS: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_smoke_test_many_conditions() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_6, string);
        rt::temp!(t_7, string);
        rt::temp!(t_2, RegistrationI32VectorDefaultRegistrationBase);
        rt::temp!(t_4, InRangeImpl<i32>);
        rt::temp!(t_3, SequenceContainerOfImplI32);
        rt::temp!(t_5, InRangeImpl<i32>);
        rt::temp!(t_8, RegistrationI32VectorRegistrationWithDomainsBase);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_registration_with_domains_base::<*mut vector<i32, allocator<i32>>, i32, TupleI32VectorI32>({
            *t.p().m() = string::with_value(c"SmokeTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_6.p().m() = string::with_value(c"ManyConditions".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_6.live();
            *t_7.p().m() = string::with_value(c"../../test/unittests/fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration::<unsafe fn(*mut vector<i32, allocator<i32>>, i32), DefaultRegistrationBaseI32>(t_2.p(), a, a_2, t_7.live(), 64, Some(many_conditions_plain));
            t_2.live().with_domains_move::<SequenceContainerOfImplI32, InRangeImpl<i32>, TupleI32VectorI32, TupleI32VectorI32, TupleI32VectorSequenceContainerOfImpl>(t_8.p(), {
                in_range(t_4.p(), 1, 2000);
                vector_of::<InRangeImpl<i32>, i32, vector<i32, allocator<i32>>, ContainerDictionary<vector<i32, allocator<i32>>>, OptionalI32VectorDictionaryEntry>(t_3.p(), t_4.live());
                t_3.live()
            }, {
                in_range(t_5.p(), 0, 3);
                t_5.live()
            });
            t_8.live()
        })
    };
}

pub unsafe fn single_string(input: Ptr<string>) {
    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i8_array(c"input".p(), c"\"V8\"".p(), input, Ptr::new(rt::literal(b"V8\0"))));
    if !gtest_ar.to_bool() {
        {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::FatalFailure,
                    c"../../test/unittests/fuzztest.cc".p(),
                    68,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
        return;
    }
}

pub unsafe fn single_string_plain(p0: *mut string) { single_string(Ptr::new(p0)) }

pub static FUZZTEST_REG_SMOKE_TEST_SINGLE_STRING: rt::Global<RegistrationToken> = rt::Global::zeroed();

pub unsafe fn start_fuzztest_reg_smoke_test_single_string() {
    _ = {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, RegistrationDefaultRegistrationBase<NoFixture, Option<unsafe fn(*mut string)>, DefaultRegistrationBase1<string>>);
        *Ptr::to(&mut RegistrationToken { _empty: 0 }).assign_string({
            *t.p().m() = string::with_value(c"SmokeTest".p(), rt::zeroed!(allocator<i8>));
            let a = t.live();
            *t_2.p().m() = string::with_value(c"SingleString".p(), rt::zeroed!(allocator<i8>));
            let a_2 = t_2.live();
            *t_3.p().m() = string::with_value(c"../../test/unittests/fuzztest.cc".p(), rt::zeroed!(allocator<i8>));
            get_registration::<unsafe fn(*mut string), DefaultRegistrationBase1<string>>(
                t_4.p(),
                a,
                a_2,
                t_3.live(),
                70,
                Some(single_string_plain),
            );
            t_4.live()
        })
    };
}
