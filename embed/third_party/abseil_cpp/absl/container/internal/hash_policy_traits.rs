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
// From third_party/abseil-cpp/absl/container/internal/hash_policy_traits.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/hash_policy_traits.rs, or alone.

use super::*;

impl<T: Copy> hash_policy_traits<FlatHashSetPolicy<T>> {
    #[inline]
    pub unsafe fn apply_flat_hash_set_policy<
        F: Copy,
        U: Copy,
        Ts0: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
    >(
        f: *mut F,
        ts: *mut T,
    ) -> U
    where
        F: CallWithArgs<*const T, T, U, Ts0, V, W, X, Y, Z, T2>,
    {
        FlatHashSetPolicy::<T>::apply_2::<F, U, Ts0, V, W, X, Y, Z, T2>(f, ts)
    }
}
