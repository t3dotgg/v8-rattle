// Copyright 2022 Google LLC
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
// From third_party/fuzztest/src/fuzztest/internal/domains/container_mutation_helpers.h
// What libv8.so has in another form than third_party/fuzztest/src/fuzztest/internal/domains/container_mutation_helpers.rs, or alone.

use super::*;
use crate::lib::memory::Allocate;

/// Trying to copy a segment from `from` to `to`, with given offsets.
/// Invalid offset that cause boundary check failures will make this function
/// return false. `is_self` tells the function whether `from` and `to` points
/// to the same object. Returns `true` iff copying results in `to` being mutated.
pub unsafe fn copy_part<T: Copy>(
    from: Ptr<vector<T, allocator<T>>>,
    to: Ptr<vector<T, allocator<T>>>,
    from_segment_start_offset: usize,
    from_segment_size: usize,
    to_segment_start_offset: usize,
    max_size: usize,
) -> bool
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
    __split_buffer<T>: rt::Destroy,
    Ptr<T>: ConstructAt,
    allocator<T>: Allocate<T>,
{
    let mut mutated = false;
    if from_segment_size == 0 {
        return mutated;
    }
    let from_segment_end_offset = from_segment_start_offset.wrapping_add(from_segment_size);
    let to_segment_end_offset = to_segment_start_offset.wrapping_add(from_segment_size);
    if from_segment_start_offset >= from.size()
        || to_segment_start_offset > to.size()
        || from_segment_end_offset > from.size()
        || to_segment_end_offset > max_size
    {
        return mutated;
    }
    if to_segment_end_offset > to.size() {
        mutated = true;
        to.resize(to_segment_end_offset);
    } else if !equal_with_last2(
        next(to.begin_mut(), to_segment_start_offset as isize),
        next(to.begin_mut(), to_segment_end_offset as isize),
        next(from.begin(), from_segment_start_offset as isize),
        next(from.begin(), from_segment_end_offset as isize),
    ) {
        mutated = true;
    }
    if !mutated {
        return mutated;
    }
    copy(
        next(from.begin(), from_segment_start_offset as isize),
        next(from.begin(), from_segment_end_offset as isize),
        next(to.begin_mut(), to_segment_start_offset as isize),
    );
    mutated
}
