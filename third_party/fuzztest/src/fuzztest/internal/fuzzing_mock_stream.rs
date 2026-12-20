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

use crate::lib::absl::functional::function_ref::FunctionRef_21;
use crate::lib::absl::types::span::Span;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::bit::has_single_bit;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FuzzingMockStream {
    pub data_stream_fn: FunctionRef_21,
    pub instruction: FuzzingMockStreamInstruction,
}

/// Instruction is used to select an implementation-specific random number
/// variate when invoking the fuzztest mock.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FuzzingMockStreamInstruction {
    /// Use the data stream to generate the random number.
    DataStreamVariate = 0,
    /// Use the LCG algorithm to generate the random number.
    LCGVariate = 1,
    /// Return the minimum value of the distribution.
    Min = 2,
    /// Return the maximum value of the distribution.
    Max = 3,
    /// Return the mean of the distribution.
    Mean = 4,
    /// Return an alternate value of the distribution. This is typically an edge
    /// case value that is unlikely to be returned by the normal distribution.
    AlternateVariate = 5,
}

impl FuzzingMockStreamInstruction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn instruction(number: u8) -> Self {
        if !matches!(number, 0..=5) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl FuzzingMockStream {
    #[inline]
    pub unsafe fn new(data_stream_fn: FunctionRef_21, instruction: FuzzingMockStreamInstruction) -> Self {
        Self { data_stream_fn, instruction }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get_next_instruction(control_stream: *mut Span<u8>) -> FuzzingMockStreamInstruction {
        if (*control_stream).empty() {
            return FuzzingMockStreamInstruction::DataStreamVariate;
        }
        let v = *(*control_stream).index(0);
        <Span<u8>>::remove_prefix(control_stream, 1);
        FuzzingMockStreamInstruction::instruction((v as i32 % 6) as u8)
    }

    #[inline]
    pub unsafe fn instruction(this: *mut Self) -> FuzzingMockStreamInstruction { (*this).instruction }

    /// Consumes bytes from the data stream to generate a random integer in the
    /// range [0, range].
    #[cfg(feature = "unittests")]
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
        if range == usize::MAX || has_single_bit(range.wrapping_add(1)) {
            // range is a mask of 2^N-1
            (x & range) as i8
        } else {
            rt::rem(x, range.wrapping_add(1)) as i8
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { Self::get_int_value_usize(this) }
}

pub trait Call: Sized {
    unsafe fn call(this: *mut Self) -> usize;
}

#[cfg(feature = "unittests")]
impl Call for FuzzingMockStream {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { FuzzingMockStream::call(this) }
}
