// Copyright 2017 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/random/internal/nonsecure_base.h

use crate::imports::GetEntropyFromRandenPool;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_f178b;
use crate::lib::third_party::abseil_cpp::absl::random::internal::randen_engine::randen_engine_usize;

/// RandenPoolSeedSeq is a custom seed sequence type where generate() fills the
/// provided buffer via the RandenPool entropy source.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandenPoolSeedSeq {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandenPoolSeedSeq_ContiguousTag {
    pub _empty: u8,
}

impl RandenPoolSeedSeq {
    /// Generate random unsigned values directly into the buffer.
    #[inline]
    pub unsafe fn generate_impl_u32_ptr(
        this: *mut Self,
        p1: RandenPoolSeedSeq_ContiguousTag,
        begin: *mut u32,
        end: *mut u32,
    ) {
        let n = __Cr_distance_T_T_73_f178b::<u32>(begin, end) as usize;
        let a = begin;
        GetEntropyFromRandenPool(a as *mut rt::c_void, size_of::<u32>().wrapping_mul(n));
    }

    #[inline]
    pub unsafe fn size(this: *mut Self) -> usize { 0 }

    #[inline]
    pub unsafe fn generate_u32_ptr(this: *mut Self, begin: *mut u32, end: *mut u32) {
        // RandomAccessIterator must be assignable from uint32_t
        if begin != end {
            // ContiguousTag indicates the common case of a known contiguous buffer,
            // which allows directly filling the buffer. In C++20,
            // std::contiguous_iterator_tag provides a mechanism for testing this
            // capability, however until Abseil's support requirements allow us to
            // assume C++20, limit checks to a few common cases.
            Self::generate_impl_u32_ptr(this, RandenPoolSeedSeq_ContiguousTag { _empty: 0 }, begin, end);
        }
    }
}

/// Each instance of NonsecureURBGBase<URBG> will be seeded by variates produced
/// by a thread-unique URBG-instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NonsecureURBGBase_randen_engine_usize {
    pub urbg_: randen_engine_usize,
}

impl NonsecureURBGBase_randen_engine_usize {
    /// Default constructor
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { Self::ConstructURBG(&raw mut (*this).urbg_); }

    /// NonsecureURBGBase::operator()()
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { randen_engine_usize::call(&raw mut (*this).urbg_) }

    #[inline]
    pub unsafe fn ConstructURBG(ret: *mut randen_engine_usize) {
        let mut seeder = rt::room!(RandenPoolSeedSeq);
        randen_engine_usize::ctor_RandenPoolSeedSeq_ref_void(ret, &raw mut seeder);
    }
}
