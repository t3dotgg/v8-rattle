// Copyright 2025 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/fuzzing_bit_gen.cc, third_party/fuzztest/src/fuzztest/fuzzing_bit_gen.h

use crate::lib::__bit::rotate::rotr_usize;
use crate::lib::initializer_list::initializer_list;
use crate::lib::third_party::abseil_cpp::absl::base::fast_type_id::FastTypeIdType;
use crate::lib::third_party::abseil_cpp::absl::base::no_destructor::NoDestructor;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::{
    absl_FunctionRef_fn_deeb6, absl_FunctionRef_fn_f86fb,
};
use crate::lib::third_party::abseil_cpp::absl::numeric::int128::{
    MakeUint128, Uint128High64, Uint128Low64, op_add, op_mul, uint128,
};
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_FastTypeIdType_fn, flat_hash_map_FastTypeIdType_a1b0,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type_FastTypeIdType_fn;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_b3e01;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f01f, container_internal_raw_hash_set_60269,
    container_internal_raw_hash_set_const_iterator_3b3d9,
};
use crate::third_party::fuzztest::src::fuzztest::internal::fuzzing_mock_stream::{
    FuzzingMockStream, fuzzing_mock_stream_instruction,
};
use crate::third_party::fuzztest::src::fuzztest::internal::register_absl_fuzzing_mocks::RegisterAbslRandomFuzzingMocks;

/// Minimal implementation of a PCG64 engine equivalent to xsl_rr_128_64.
#[inline]
pub unsafe fn multiplier() -> uint128 { MakeUint128(0x2360ed051fc65da4, 0x4385df649fccf645) }

#[inline]
pub unsafe fn increment() -> uint128 { MakeUint128(0x5851f42d4c957f2d, 0x14057b7ef767814f) }

#[inline]
pub unsafe fn lcg(s: uint128) -> uint128 { op_add(op_mul(s, multiplier()), increment()) }

#[inline]
pub unsafe fn mix(state: uint128) -> usize {
    let h = Uint128High64(state);
    let rotate = h >> 58;
    let s = Uint128Low64(state) ^ h;
    rotr_usize(s, rotate as i32)
}

#[inline]
pub unsafe fn GetSeedFromDataStream(data_stream: *mut Span<u8, *const u8>) -> usize {
    // Seed the internal URBG with the first 8 bytes of the data stream.
    let mut stream_seed: usize = 0x6C7FD535EDC7A62D;
    if !(*data_stream).empty() {
        let num_bytes: usize = size_of::<usize>().min((*data_stream).size());
        rt::memcpy(&raw mut stream_seed as *mut rt::c_void, (*data_stream).data() as *const rt::c_void, num_bytes);
        Span::<u8, *const u8>::remove_prefix(data_stream, num_bytes);
    }
    stream_seed
}

impl FuzzingBitGen {
    pub unsafe fn ctor(this: *mut Self, data_stream: Span<u8, *const u8>) {
        (*this).urbg_state_ = uint128::new(0);
        (*this).control_stream_ = Span::<u8, *const u8>::new_T_302(initializer_list::<u8>::new());
        (*this).data_stream_ = data_stream;
        Self::seed(this, GetSeedFromDataStream(&raw mut (*this).data_stream_));
    }

    /// Create a FuzzingBitGen from an unowned fuzzed `data_stream` source, an
    /// optional `control_stream` source, and an optional `seed_value`.
    /// Both streams must outlive the FuzzingBitGen.
    pub unsafe fn ctor_Span_const_u8(
        this: *mut Self,
        data_stream: Span<u8, *const u8>,
        control_stream: Span<u8, *const u8>,
        seed_value: usize,
    ) {
        (*this).urbg_state_ = uint128::new(0);
        (*this).control_stream_ = control_stream;
        (*this).data_stream_ = data_stream;
        Self::seed(this, seed_value);
    }

    /// Consumes up to x bytes from the data stream, or if there are no remaining
    /// bytes, returns bytes from the internal LCG PRNG.
    /// `result` points to a buffer that is pre-initialized as the entire buffer
    /// may not be overwritten.
    pub unsafe fn DataStreamFn(this: *mut Self, use_lcg: bool, result: *mut rt::c_void, result_size: usize) {
        if !use_lcg && !(*this).data_stream_.empty() {
            // Consume up to result_size bytes from the data stream and copy to result.
            // leaving the remaining bytes unchanged.
            let n = result_size.min((*this).data_stream_.size());
            rt::memcpy(result, (*this).data_stream_.data() as *const rt::c_void, n);
            Span::<u8, *const u8>::remove_prefix(&raw mut (*this).data_stream_, n);
            return;
        }
        // The stream is expired. Generate up to 16 bytes from the LCG, and copy to
        // result, leaving the remaining bytes unchanged.
        //
        // NOTE: This will satisfy uniform values up to uint128, however it
        // will not fill longer string values.
        (*this).urbg_state_ = lcg((*this).urbg_state_);
        let mut x = mix((*this).urbg_state_);
        rt::memcpy(result, &raw mut x as *const rt::c_void, result_size.min(size_of::<usize>()));
        if result_size > size_of::<usize>() {
            (*this).urbg_state_ = lcg((*this).urbg_state_);
            x = mix((*this).urbg_state_);
            rt::memcpy(
                (result as *mut u8).add(size_of::<usize>()) as *mut rt::c_void,
                &raw mut x as *const rt::c_void,
                result_size.wrapping_sub(size_of::<usize>()).min(size_of::<usize>()),
            );
        }
    }

    pub unsafe fn call(this: *mut Self) -> usize {
        // Use the control stream to determine the return value.
        let instruction = FuzzingMockStream::GetNextInstruction(&raw mut (*this).control_stream_);
        match instruction {
            fuzzing_mock_stream_instruction::kMin => return 0,
            fuzzing_mock_stream_instruction::kMax => return usize::MAX,
            fuzzing_mock_stream_instruction::kMean => return usize::MAX / 2,
            _ => {}
        }
        let mut x: usize = 0;
        Self::DataStreamFn(
            this,
            instruction == fuzzing_mock_stream_instruction::kLCGVariate,
            &raw mut x as *mut rt::c_void,
            size_of::<usize>(),
        );
        x
    }

    pub unsafe fn seed(this: *mut Self, seed_value: usize) {
        let tmp = uint128::new_usize(seed_value);
        (*this).urbg_state_ = lcg(op_add(tmp, increment()));
    }

    /// InvokeMock meets the requirements of absl::BitGenRef::InvokeMock.
    /// This method detects whether the key has been registered as supported,
    /// and, if so, returns a value derived from `data_stream_`.
    pub unsafe fn InvokeMock(
        this: *mut Self,
        key_id: FastTypeIdType,
        args_tuple: *mut rt::c_void,
        result: *mut rt::c_void,
    ) -> bool {
        if FuzzingBitGen_InvokeMock_fuzzing_map_guard.begin() {
            {
                let mut t_2 = rt::room!(FuzzingBitGen_InvokeMock_Lambda_136);
                rt::temp!(t_1, flat_hash_map_FastTypeIdType_a1b0);
                NoDestructor::<flat_hash_map_FastTypeIdType_a1b0, 16>::ctor(
                    FuzzingBitGen_InvokeMock_fuzzing_map.start(),
                    {
                        FuzzingBitGen_InvokeMock_Lambda_136::call(t_1.p(), {
                            t_2 = FuzzingBitGen_InvokeMock_Lambda_136 { _empty: 0 };
                            &raw const t_2
                        });
                        t_1.live()
                    },
                );
            }
            FuzzingBitGen_InvokeMock_fuzzing_map_guard.end();
        }
        let it =
            container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::find_FastTypeIdType_const(
                NoDestructor::<flat_hash_map_FastTypeIdType_a1b0, 16>::op_arrow(
                    FuzzingBitGen_InvokeMock_fuzzing_map.p(),
                ) as *const container_internal_raw_hash_set_60269<FlatHashMapPolicy_FastTypeIdType_fn>,
                &raw const key_id,
            );
        if container_internal_op_eq_const_iterator_ref_const_iterator_ref_1f01f::<
            FlatHashMapPolicy_FastTypeIdType_fn,
            map_slot_type_FastTypeIdType_fn,
        >(
            &raw const it,
            &container_internal_raw_hash_set_60269::<FlatHashMapPolicy_FastTypeIdType_fn>::end_const::<
                map_slot_type_FastTypeIdType_fn,
            >(NoDestructor::<flat_hash_map_FastTypeIdType_a1b0, 16>::op_arrow(
                FuzzingBitGen_InvokeMock_fuzzing_map.p(),
            )
                as *const container_internal_raw_hash_set_60269<FlatHashMapPolicy_FastTypeIdType_fn>),
        ) {
            return false;
        }
        let instruction = FuzzingMockStream::GetNextInstruction(&raw mut (*this).control_stream_);
        let use_lcg = instruction == fuzzing_mock_stream_instruction::kLCGVariate;
        rt::known(
            (*container_internal_raw_hash_set_const_iterator_3b3d9::<
                FlatHashMapPolicy_FastTypeIdType_fn,
                map_slot_type_FastTypeIdType_fn,
            >::op_arrow(&raw const it))
            .second,
        )(
            FuzzingMockStream::new(
                absl_FunctionRef_fn_deeb6::absl_new_Lambda_void_Lambda_ref_111_fe698(
                    &mut FuzzingBitGen_InvokeMock_Lambda_154 { this_: this, use_lcg },
                ),
                instruction,
            ),
            args_tuple,
            result,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingBitGen_InvokeMock_Lambda_136 {
    pub _empty: u8,
}

pub static FuzzingBitGen_InvokeMock_fuzzing_map: rt::Late<NoDestructor<flat_hash_map_FastTypeIdType_a1b0, 16>> =
    rt::Late::zeroed();

pub static FuzzingBitGen_InvokeMock_fuzzing_map_guard: rt::StaticGuard = rt::StaticGuard::new();

impl FuzzingBitGen_InvokeMock_Lambda_136 {
    #[inline]
    pub unsafe fn call(ret: *mut flat_hash_map_FastTypeIdType_a1b0, this: *const Self) {
        *ret = flat_hash_map_FastTypeIdType_a1b0::absl_new_62f29();
        let _map = rt::guard(ret);
        let mut register_fn = FuzzingBitGen_InvokeMock_Lambda_call_Lambda { map: ret };
        RegisterAbslRandomFuzzingMocks(absl_FunctionRef_fn_f86fb::absl_new_Lambda_ref_void_Lambda_ref_111_64c5d(
            &raw mut register_fn,
        ));
        core::mem::forget(_map);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingBitGen_InvokeMock_Lambda_call_Lambda {
    pub map: *mut flat_hash_map_FastTypeIdType_a1b0,
}

impl FuzzingBitGen_InvokeMock_Lambda_call_Lambda {
    #[inline]
    pub unsafe fn call_fn(
        this: *const Self,
        key: FastTypeIdType,
        fn_: Option<unsafe fn(FuzzingMockStream, *mut rt::c_void, *mut rt::c_void)>,
    ) {
        *container_internal_raw_hash_map_b3e01::<FlatHashMapPolicy_FastTypeIdType_fn>::op_index_FastTypeIdType_0cb4(
            (*this).map as *mut container_internal_raw_hash_map_b3e01<FlatHashMapPolicy_FastTypeIdType_fn>,
            &raw const key,
        ) = fn_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingBitGen_InvokeMock_Lambda_154 {
    pub this_: *mut FuzzingBitGen,
    pub use_lcg: bool,
}

impl FuzzingBitGen_InvokeMock_Lambda_154 {
    #[inline]
    pub unsafe fn call(this: *const Self, result: *mut rt::c_void, n: usize) {
        FuzzingBitGen::DataStreamFn((*this).this_, (*this).use_lcg, result, n);
    }
}

/// FuzzingBitGen is a BitGen instance which uses the Abseil mock mechanisms
/// to return distribution-specific variates based on the underlying control
/// and data streams. The specific sequence generated by a FuzzingBitGen may
/// vary due to the underlying code paths and whether implementation details
/// change, such as adding support for new distributions, etc.
///
/// The `control stream` is a sequence of control bytes which modifies the
/// behavior of the mocked distribution functions, such as returning min,
/// max, mean, or alternate values. When the control stream is exhausted,
/// it is not reused; it behaves as though it were zero-padded.
///
/// The `data_stream` is used to provide the random values for the mocked
/// distribution functions, as well as an internal URBG used for non-mocked
/// functions, such as std::shuffle(...).  When the data stream is exhausted,
/// it is *not* reused (wrapped around), instead the internal URBG is used as
/// the source of random variates.
///
/// The `seed_value` is used to seed the internal URBG.
///
/// NOTE: After both control and data streams are exhausted, FuzzingBitGen falls
/// back to an internal LCG PRNG, which should avoid infinite loops in fuzzed
/// functions.
///
/// This type is thread-compatible, but not thread-safe.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingBitGen {
    pub urbg_state_: uint128,
    pub control_stream_: Span<u8, *const u8>,
    pub data_stream_: Span<u8, *const u8>,
}
