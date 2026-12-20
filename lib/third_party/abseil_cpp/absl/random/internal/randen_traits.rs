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
// From third_party/abseil-cpp/absl/random/internal/randen_traits.h

// RandenTraits contains the basic algorithm traits, such as the size of the
// state, seed, sponge, etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RandenTraits {
    pub _empty: u8,
}

impl RandenTraits {
    // Size of the entire sponge / state for the randen PRNG.
    pub const kStateBytes: usize = 256;

    // Size of the 'inner' (inaccessible) part of the sponge. Larger values would
    // require more frequent calls to RandenGenerate.
    pub const kCapacityBytes: usize = 16;

    // Size of the default seed consumed by the sponge.
    pub const kSeedBytes: usize = Self::kStateBytes - Self::kCapacityBytes;
}
