//
// Copyright 2018 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/random/internal/distribution_caller.h

use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::{
    absl_FastTypeId_fn_66_0d4ad, absl_FastTypeId_fn_66_11125, absl_FastTypeId_fn_66_1f1f1, absl_FastTypeId_fn_66_210e0,
    absl_FastTypeId_fn_66_317e6, absl_FastTypeId_fn_66_31b07, absl_FastTypeId_fn_66_54ecd, absl_FastTypeId_fn_66_5746a,
    absl_FastTypeId_fn_66_712f6, absl_FastTypeId_fn_66_87b2d, absl_FastTypeId_fn_66_8b395, absl_FastTypeId_fn_66_b022d,
    absl_FastTypeId_fn_66_b6205, absl_FastTypeId_fn_66_b8364, absl_FastTypeId_fn_66_bb931, absl_FastTypeId_fn_66_bd875,
    absl_FastTypeId_fn_66_c2f73, absl_FastTypeId_fn_66_c3379, absl_FastTypeId_fn_66_d6219, absl_FastTypeId_fn_66_d8baf,
    absl_FastTypeId_fn_66_e6662, absl_FastTypeId_fn_66_e82f3, absl_FastTypeId_fn_66_f31c6, absl_FastTypeId_fn_66_f3a2b,
    absl_FastTypeId_fn_66_fbf13,
};
use crate::lib::third_party::abseil_cpp::absl::random::bernoulli_distribution::bernoulli_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::third_party::abseil_cpp::absl::random::internal::uniform_helper::{
    IntervalClosedClosedTag, IntervalClosedOpenTag, IntervalOpenClosedTag, UniformDistributionWrapper_u32,
};
use crate::lib::third_party::abseil_cpp::absl::random::mocking_access::RandomMockingAccess;
use crate::lib::third_party::abseil_cpp::absl::random::poisson_distribution::poisson_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::random::BitGen;
use crate::lib::third_party::abseil_cpp::absl::random::uniform_int_distribution::{
    absl_uniform_int_distribution_i8_e3019, uniform_int_distribution, uniform_int_distribution_u16,
    uniform_int_distribution_u32, uniform_int_distribution_u8, uniform_int_distribution_usize,
};
use crate::lib::third_party::abseil_cpp::absl::random::uniform_real_distribution::uniform_real_distribution;
use crate::lib::third_party::abseil_cpp::absl::random::zipf_distribution::{zipf_distribution, zipf_distribution_usize};
use crate::src::copies::lib::tuple::tuple_i32_i32;
use crate::test_::unittests::copies::lib::tuple::{
    __Cr_tuple_IntervalClosedClosedTag_i8_i8_8edf5, __Cr_tuple_IntervalClosedOpenTag_i8_i8_82e83,
    __Cr_tuple_IntervalOpenClosedTag_i8_i8_254b1, make_from_tuple_0471, make_from_tuple_06c5, make_from_tuple_0989,
    make_from_tuple_0996, make_from_tuple_0c36, make_from_tuple_1ded, make_from_tuple_1f83, make_from_tuple_5148,
    make_from_tuple_8a75, make_from_tuple_914d, make_from_tuple_aae8, make_from_tuple_ab82, make_from_tuple_ace9,
    make_from_tuple_ade4, make_from_tuple_bc5d, make_from_tuple_c30b, make_from_tuple_cdc0, make_from_tuple_d8d4,
    make_from_tuple_e243, make_from_tuple_e57b, make_from_tuple_e65e, make_from_tuple_f0f4, make_from_tuple_f8c2,
    make_from_tuple_fdb5, make_from_tuple_fdf5, tuple_7de6, tuple_IntervalClosedClosedTag_i32_i32,
    tuple_IntervalClosedClosedTag_u16_u16, tuple_IntervalClosedClosedTag_u32_u32, tuple_IntervalClosedClosedTag_u8_u8,
    tuple_IntervalClosedOpenTag_f64_f64, tuple_IntervalClosedOpenTag_i32_i32, tuple_IntervalClosedOpenTag_u16_u16,
    tuple_IntervalClosedOpenTag_u32_u32, tuple_IntervalClosedOpenTag_u8_u8, tuple_IntervalOpenClosedTag_f64_f64,
    tuple_IntervalOpenClosedTag_i32_i32, tuple_IntervalOpenClosedTag_u16_u16, tuple_IntervalOpenClosedTag_u32_u32,
    tuple_IntervalOpenClosedTag_u8_u8, tuple_f64, tuple_f64_f64, tuple_i32_f64_f64, tuple_usize_f64_f64,
    tuple_usize_usize,
};

// DistributionCaller provides an opportunity to overload the general
// mechanism for calling a distribution, allowing for mock-RNG classes
// to intercept such calls.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DistributionCaller_BitGen {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DistributionCaller_BitGenRef {
    pub _empty: u8,
}

impl DistributionCaller_BitGen {
    // Default implementation of distribution caller.
    #[inline]
    pub unsafe fn Impl_UniformDistributionWrapper_u32(p1: false_type, urbg: *mut BitGen) -> u32 {
        let mut dist = UniformDistributionWrapper_u32::new();
        uniform_int_distribution_u32::call_BitGen(&raw mut dist.base, urbg)
    }
}

impl DistributionCaller_BitGenRef {
    // Mock implementation of distribution caller.
    // The underlying KeyT must match the KeyT constructed by MockOverloadSet.
    #[inline]
    pub unsafe fn Impl_bernoulli_distribution_f64_ref(p1: true_type, urbg: *mut BitGenRef, args: f64) -> bool {
        let mut arg_tuple = tuple_f64::new_f64_ref_0(args);
        let mut result = false;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_b6205(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_fdb5(&raw mut arg_tuple);
            result = bernoulli_distribution::call_BitGenRef(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_poisson_distribution_f64_ref(p1: true_type, urbg: *mut BitGenRef, args: f64) -> i32 {
        let mut arg_tuple = tuple_f64::new_f64_ref_0(args);
        let mut result: i32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_d6219(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_aae8(&raw mut arg_tuple);
            result = poisson_distribution::call_BitGenRef(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_ea59(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        let mut arg_tuple = __Cr_tuple_IntervalClosedClosedTag_i8_i8_8edf5::new_c8dd(args, args_4, args_5);
        let mut result: i8 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_f3a2b(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_ab82(&raw mut arg_tuple);
            result = absl_uniform_int_distribution_i8_e3019::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_1e29(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        let mut arg_tuple = __Cr_tuple_IntervalClosedOpenTag_i8_i8_82e83::new_c0c6(args, args_4, args_5);
        let mut result: i8 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_8b395(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_fdf5(&raw mut arg_tuple);
            result = absl_uniform_int_distribution_i8_e3019::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_3407(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: i8,
        args_5: i8,
    ) -> i8 {
        let mut arg_tuple = __Cr_tuple_IntervalOpenClosedTag_i8_i8_254b1::new_8231(args, args_4, args_5);
        let mut result: i8 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_31b07(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_e243(&raw mut arg_tuple);
            result = absl_uniform_int_distribution_i8_e3019::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_4ba8(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: f64,
        args_5: f64,
    ) -> f64 {
        let mut arg_tuple = tuple_IntervalClosedOpenTag_f64_f64::new_ad18(args, args_4, args_5);
        let mut result = 0.0f64;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_b8364(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_0996(&raw mut arg_tuple);
            result = uniform_real_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_a6e0(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: f64,
        args_5: f64,
    ) -> f64 {
        let mut arg_tuple = tuple_IntervalOpenClosedTag_f64_f64::new_ed56(args, args_4, args_5);
        let mut result = 0.0f64;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_b022d(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_e57b(&raw mut arg_tuple);
            result = uniform_real_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_de55(p1: true_type, urbg: *mut BitGenRef, args: f64, args_4: f64) -> f64 {
        let mut arg_tuple = tuple_f64_f64::new_f64_ref_f64_ref_0(args, args_4);
        let mut result = 0.0f64;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_1f1f1(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_c30b(&raw mut arg_tuple);
            result = uniform_real_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_1f97(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_IntervalClosedClosedTag_i32_i32::new_f306(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_e6662(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_0989(&raw mut arg_tuple);
            result = uniform_int_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_c725(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_IntervalClosedOpenTag_i32_i32::new_8844(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_d8baf(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_f0f4(&raw mut arg_tuple);
            result = uniform_int_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_81b8(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: i32,
        args_5: i32,
    ) -> i32 {
        let mut arg_tuple = tuple_IntervalOpenClosedTag_i32_i32::new_217e(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_c3379(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_0c36(&raw mut arg_tuple);
            result = uniform_int_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_4446(p1: true_type, urbg: *mut BitGenRef, args: i32, args_4: i32) -> i32 {
        let mut arg_tuple = tuple_i32_i32::new_i32_ref_i32_ref_0(args, args_4);
        let mut result: i32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_bd875(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_e65e(&raw mut arg_tuple);
            result = uniform_int_distribution::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_80cd(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        let mut arg_tuple = tuple_IntervalClosedClosedTag_u8_u8::new_1a7f(args, args_4, args_5);
        let mut result: u8 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_f31c6(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_5148(&raw mut arg_tuple);
            result = uniform_int_distribution_u8::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_628a(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        let mut arg_tuple = tuple_IntervalClosedOpenTag_u8_u8::new_b277(args, args_4, args_5);
        let mut result: u8 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_87b2d(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_06c5(&raw mut arg_tuple);
            result = uniform_int_distribution_u8::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_30d9(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u8,
        args_5: u8,
    ) -> u8 {
        let mut arg_tuple = tuple_IntervalOpenClosedTag_u8_u8::new_f023(args, args_4, args_5);
        let mut result: u8 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_0d4ad(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_8a75(&raw mut arg_tuple);
            result = uniform_int_distribution_u8::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_1ba5(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        let mut arg_tuple = tuple_IntervalClosedClosedTag_u32_u32::new_99b5(args, args_4, args_5);
        let mut result: u32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_bb931(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_914d(&raw mut arg_tuple);
            result = uniform_int_distribution_u32::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_55f4(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        let mut arg_tuple = tuple_IntervalClosedOpenTag_u32_u32::new_08cd(args, args_4, args_5);
        let mut result: u32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_5746a(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_ace9(&raw mut arg_tuple);
            result = uniform_int_distribution_u32::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_f245(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u32,
        args_5: u32,
    ) -> u32 {
        let mut arg_tuple = tuple_IntervalOpenClosedTag_u32_u32::new_096a(args, args_4, args_5);
        let mut result: u32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_54ecd(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_cdc0(&raw mut arg_tuple);
            result = uniform_int_distribution_u32::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_5192(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: usize,
        args_5: usize,
    ) -> usize {
        let mut arg_tuple = tuple_7de6::new_97e2(args, args_4, args_5);
        let mut result: usize = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_317e6(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_0471(&raw mut arg_tuple);
            result = uniform_int_distribution_usize::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_962b(p1: true_type, urbg: *mut BitGenRef, args: usize, args_4: usize) -> usize {
        let mut arg_tuple = tuple_usize_usize::new_usize_ref_usize_ref_0(args, args_4);
        let mut result: usize = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_e82f3(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_bc5d(&raw mut arg_tuple);
            result = uniform_int_distribution_usize::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_50ee(p1: true_type, urbg: *mut BitGenRef, args: usize, args_4: usize) -> usize {
        let mut arg_tuple = tuple_usize_usize::new_usize_usize_0(args, args_4);
        let mut result: usize = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_e82f3(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_bc5d(&raw mut arg_tuple);
            result = uniform_int_distribution_usize::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_dd7e(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        let mut arg_tuple = tuple_IntervalClosedClosedTag_u16_u16::new_fbc5(args, args_4, args_5);
        let mut result: u16 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_712f6(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_ade4(&raw mut arg_tuple);
            result = uniform_int_distribution_u16::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_11ec(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalClosedOpenTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        let mut arg_tuple = tuple_IntervalClosedOpenTag_u16_u16::new_2981(args, args_4, args_5);
        let mut result: u16 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_fbf13(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_d8d4(&raw mut arg_tuple);
            result = uniform_int_distribution_u16::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_415e(
        p1: true_type,
        urbg: *mut BitGenRef,
        args: IntervalOpenClosedTag,
        args_4: u16,
        args_5: u16,
    ) -> u16 {
        let mut arg_tuple = tuple_IntervalOpenClosedTag_u16_u16::new_8e14(args, args_4, args_5);
        let mut result: u16 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_c2f73(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_1f83(&raw mut arg_tuple);
            result = uniform_int_distribution_u16::call_BitGenRef(&raw mut dist.base, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_273d(p1: true_type, urbg: *mut BitGenRef, args: i32, args_4: f64, args_5: f64) -> i32 {
        let mut arg_tuple = tuple_i32_f64_f64::new_i32_ref_f64_ref_f64_ref_0(args, args_4, args_5);
        let mut result: i32 = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_210e0(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_f8c2(&raw mut arg_tuple);
            result = zipf_distribution::call_BitGenRef(&raw mut dist, urbg);
        }
        result
    }

    #[inline]
    pub unsafe fn Impl_0b51(p1: true_type, urbg: *mut BitGenRef, args: usize, args_4: f64, args_5: f64) -> usize {
        let mut arg_tuple = tuple_usize_f64_f64::new_usize_ref_f64_ref_f64_ref_0(args, args_4, args_5);
        let mut result: usize = 0;
        if !RandomMockingAccess::InvokeMock_BitGenRef(
            urbg,
            absl_FastTypeId_fn_66_11125(),
            &raw mut arg_tuple as *mut rt::c_void,
            &raw mut result as *mut rt::c_void,
        ) {
            let mut dist = make_from_tuple_1ded(&raw mut arg_tuple);
            result = zipf_distribution_usize::call_BitGenRef(&raw mut dist, urbg);
        }
        result
    }
}

impl DistributionCaller_BitGen {
    // Default implementation of distribution caller.
    #[inline]
    pub unsafe fn Call_UniformDistributionWrapper_u32(urbg: *mut BitGen) -> u32 {
        Self::Impl_UniformDistributionWrapper_u32(false_type { _empty: 0 }, urbg)
    }
}

impl DistributionCaller_BitGenRef {
    #[inline]
    pub unsafe fn Call_bernoulli_distribution_f64_ref(urbg: *mut BitGenRef, args: f64) -> bool {
        Self::Impl_bernoulli_distribution_f64_ref(true_type { _empty: 0 }, urbg, args)
    }

    #[inline]
    pub unsafe fn Call_poisson_distribution_f64_ref(urbg: *mut BitGenRef, args: f64) -> i32 {
        Self::Impl_poisson_distribution_f64_ref(true_type { _empty: 0 }, urbg, args)
    }

    #[inline]
    pub unsafe fn Call_53ca(urbg: *mut BitGenRef, args: IntervalClosedClosedTag, args_3: i8, args_4: i8) -> i8 {
        Self::Impl_ea59(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_333c(urbg: *mut BitGenRef, args: IntervalClosedOpenTag, args_3: i8, args_4: i8) -> i8 {
        Self::Impl_1e29(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_86b2(urbg: *mut BitGenRef, args: IntervalOpenClosedTag, args_3: i8, args_4: i8) -> i8 {
        Self::Impl_3407(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_0638(urbg: *mut BitGenRef, args: IntervalClosedOpenTag, args_3: f64, args_4: f64) -> f64 {
        Self::Impl_4ba8(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_8f80(urbg: *mut BitGenRef, args: IntervalOpenClosedTag, args_3: f64, args_4: f64) -> f64 {
        Self::Impl_a6e0(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_e5a5(urbg: *mut BitGenRef, args: f64, args_3: f64) -> f64 {
        Self::Impl_de55(true_type { _empty: 0 }, urbg, args, args_3)
    }

    #[inline]
    pub unsafe fn Call_34b2(urbg: *mut BitGenRef, args: IntervalClosedClosedTag, args_3: i32, args_4: i32) -> i32 {
        Self::Impl_1f97(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_4872(urbg: *mut BitGenRef, args: IntervalClosedOpenTag, args_3: i32, args_4: i32) -> i32 {
        Self::Impl_c725(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_6983(urbg: *mut BitGenRef, args: IntervalOpenClosedTag, args_3: i32, args_4: i32) -> i32 {
        Self::Impl_81b8(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_e0b9(urbg: *mut BitGenRef, args: i32, args_3: i32) -> i32 {
        Self::Impl_4446(true_type { _empty: 0 }, urbg, args, args_3)
    }

    #[inline]
    pub unsafe fn Call_0a68(urbg: *mut BitGenRef, args: IntervalClosedClosedTag, args_3: u8, args_4: u8) -> u8 {
        Self::Impl_80cd(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_41db(urbg: *mut BitGenRef, args: IntervalClosedOpenTag, args_3: u8, args_4: u8) -> u8 {
        Self::Impl_628a(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_9825(urbg: *mut BitGenRef, args: IntervalOpenClosedTag, args_3: u8, args_4: u8) -> u8 {
        Self::Impl_30d9(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_a8ed(urbg: *mut BitGenRef, args: IntervalClosedClosedTag, args_3: u32, args_4: u32) -> u32 {
        Self::Impl_1ba5(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_4a51(urbg: *mut BitGenRef, args: IntervalClosedOpenTag, args_3: u32, args_4: u32) -> u32 {
        Self::Impl_55f4(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_64f5(urbg: *mut BitGenRef, args: IntervalOpenClosedTag, args_3: u32, args_4: u32) -> u32 {
        Self::Impl_f245(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_6073(
        urbg: *mut BitGenRef,
        args: IntervalClosedClosedTag,
        args_3: usize,
        args_4: usize,
    ) -> usize {
        Self::Impl_5192(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_35ee(urbg: *mut BitGenRef, args: usize, args_3: usize) -> usize {
        Self::Impl_962b(true_type { _empty: 0 }, urbg, args, args_3)
    }

    #[inline]
    pub unsafe fn Call_a1cd(urbg: *mut BitGenRef, args: usize, args_3: usize) -> usize {
        Self::Impl_50ee(true_type { _empty: 0 }, urbg, args, args_3)
    }

    #[inline]
    pub unsafe fn Call_e67b(urbg: *mut BitGenRef, args: IntervalClosedClosedTag, args_3: u16, args_4: u16) -> u16 {
        Self::Impl_dd7e(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_4844(urbg: *mut BitGenRef, args: IntervalClosedOpenTag, args_3: u16, args_4: u16) -> u16 {
        Self::Impl_11ec(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_c0fe(urbg: *mut BitGenRef, args: IntervalOpenClosedTag, args_3: u16, args_4: u16) -> u16 {
        Self::Impl_415e(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_8871(urbg: *mut BitGenRef, args: i32, args_3: f64, args_4: f64) -> i32 {
        Self::Impl_273d(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_6aa4(urbg: *mut BitGenRef, args: usize, args_3: f64, args_4: f64) -> usize {
        Self::Impl_0b51(true_type { _empty: 0 }, urbg, args, args_3, args_4)
    }
}
