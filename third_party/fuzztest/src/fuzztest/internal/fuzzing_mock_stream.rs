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
// From third_party/fuzztest/src/fuzztest/internal/fuzzing_mock_stream.h

use crate::lib::__bit::has_single_bit::has_single_bit_usize;
use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_deeb6;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingMockStream {
    pub data_stream_fn_: absl_FunctionRef_fn_deeb6,
    pub instruction_: FuzzingMockStream_Instruction,
}

/// Instruction is used to select an implementation-specific random number
/// variate when invoking the fuzztest mock.
pub type FuzzingMockStream_Instruction = u8;
pub mod fuzzing_mock_stream_instruction {
    /// Use the data stream to generate the random number.
    pub const kDataStreamVariate: u8 = 0;
    /// Use the LCG algorithm to generate the random number.
    pub const kLCGVariate: u8 = 1;
    /// Return the minimum value of the distribution.
    pub const kMin: u8 = 2;
    /// Return the maximum value of the distribution.
    pub const kMax: u8 = 3;
    /// Return the mean of the distribution.
    pub const kMean: u8 = 4;
    /// Return an alternate value of the distribution. This is typically an edge
    /// case value that is unlikely to be returned by the normal distribution.
    pub const kAlternateVariate: u8 = 5;
}

impl FuzzingMockStream {
    #[inline]
    pub unsafe fn new(data_stream_fn: absl_FunctionRef_fn_deeb6, instruction: FuzzingMockStream_Instruction) -> Self {
        Self { data_stream_fn_: data_stream_fn, instruction_: instruction }
    }

    #[inline]
    pub unsafe fn GetNextInstruction(control_stream: *mut Span<u8, *const u8>) -> FuzzingMockStream_Instruction {
        if (*control_stream).empty() {
            return fuzzing_mock_stream_instruction::kDataStreamVariate;
        }
        let v = *(*control_stream).absl_op_index_usize_const_f35fb(0);
        Span::<u8, *const u8>::remove_prefix(control_stream, 1);
        (v as i32 % 6) as FuzzingMockStream_Instruction
    }

    #[inline]
    pub unsafe fn instruction(this: *mut Self) -> FuzzingMockStream_Instruction { (*this).instruction_ }

    #[inline]
    pub unsafe fn get_int_value_u8(this: *mut Self) -> u8 {
        let mut x: u8 = 0;
        (*this).data_stream_fn_.call_T_T_const(&raw mut x as *mut rt::c_void, size_of::<u8>());
        x
    }

    #[inline]
    pub unsafe fn get_int_value_u32(this: *mut Self) -> u32 {
        let mut x: u32 = 0;
        (*this).data_stream_fn_.call_T_T_const(&raw mut x as *mut rt::c_void, size_of::<u32>());
        x
    }

    #[inline]
    pub unsafe fn get_int_value_usize(this: *mut Self) -> usize {
        let mut x: usize = 0;
        (*this).data_stream_fn_.call_T_T_const(&raw mut x as *mut rt::c_void, size_of::<usize>());
        x
    }

    #[inline]
    pub unsafe fn get_int_value_u16(this: *mut Self) -> u16 {
        let mut x: u16 = 0;
        (*this).data_stream_fn_.call_T_T_const(&raw mut x as *mut rt::c_void, size_of::<u16>());
        x
    }

    /// Consumes bytes from the data stream to generate a random integer in the
    /// range [0, range].
    #[inline]
    pub unsafe fn get_int_value_in_range(this: *mut Self, range: usize) -> i8 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i8
        } else {
            rt::rem(x, range.wrapping_add(1)) as i8
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_i32(this: *mut Self, range: usize) -> i32 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i32
        } else {
            rt::rem(x, range.wrapping_add(1)) as i32
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_i64(this: *mut Self, range: usize) -> i64 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i64
        } else {
            rt::rem(x, range.wrapping_add(1)) as i64
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_isize(this: *mut Self, range: usize) -> isize {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as isize
        } else {
            rt::rem(x, range.wrapping_add(1)) as isize
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_i16(this: *mut Self, range: usize) -> i16 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i16
        } else {
            rt::rem(x, range.wrapping_add(1)) as i16
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u8(this: *mut Self, range: usize) -> u8 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u8
        } else {
            rt::rem(x, range.wrapping_add(1)) as u8
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u32(this: *mut Self, range: usize) -> u32 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u32
        } else {
            rt::rem(x, range.wrapping_add(1)) as u32
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u64(this: *mut Self, range: usize) -> u64 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u64
        } else {
            rt::rem(x, range.wrapping_add(1)) as u64
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_usize(this: *mut Self, range: usize) -> usize {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            x & range
        } else {
            rt::rem(x, range.wrapping_add(1))
        }
    }

    #[inline]
    pub unsafe fn get_int_value_in_range_u16(this: *mut Self, range: usize) -> u16 {
        if range == 0 {
            return 0;
        }
        let x: usize = if range <= u8::MAX as usize {
            Self::get_int_value_u8(this) as usize
        } else if range <= u16::MAX as usize {
            Self::get_int_value_u16(this) as usize
        } else if range <= u32::MAX as usize {
            Self::get_int_value_u32(this) as usize
        } else {
            Self::get_int_value_usize(this)
        };
        if range == usize::MAX || has_single_bit_usize(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as u16
        } else {
            rt::rem(x, range.wrapping_add(1)) as u16
        }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { Self::get_int_value_usize(this) }
}
