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
// From third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc, third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.h

use crate::imports::construct_with_file_and_failure_msg;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::absl::log::internal::log_message::LogMessageFatal;
use crate::lib::absl::log::internal::voidify::Voidify;
use crate::lib::absl::random::bit_gen_ref::BitGenRef;
use crate::lib::absl::random::discrete_distribution::discrete_distribution;
use crate::lib::absl::random::distributions::{bernoulli, uniform_bit_gen_ref};
use crate::lib::absl::types::source_location::{PrivateTag, SourceLocation};
use crate::lib::algorithm::{__unwrap_iter_impl, lower_bound_with_comp, reverse, sort_with_comp_2};
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, distance, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::queue::queue;
use crate::lib::string::{add_str_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::vector::{VectorI32Optional, VectorI32Vector, VectorLastEdgeAndCounter, vector};
use crate::src::copies::lib::optional::eq_value_i32;
use crate::src::copies::lib::vector::VectorBool;
use crate::test_::unittests::copies::lib::optional::ne;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapI32I32, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorI32FlatHashMapPolicyI32, raw_hash_set_2,
};
use crate::third_party::abseil_cpp::absl::status::status::{Status, internal_error, invalid_argument_error};
use crate::third_party::abseil_cpp::absl::status::statusor::StatusOr;
use crate::third_party::re2::src::re2::prog::{Prog, ProgMatchKind};
use crate::third_party::re2::src::re2::regexp::Regexp;
use rt::{Place as _, Ptr, Text as _};

/// Represents the deterministic finite automaton (DFA) of a regular expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFA {
    pub states: vector<RegexpDFAState, allocator<RegexpDFAState>>,
    pub end_state_id: i32,
}

impl RegexpDFA {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { states: vector::new_copy_vector(other.states.p()), end_state_id: other.end_state_id }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.states.destroy_2(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFAState {
    pub next: vector<StateTransition, allocator<StateTransition>>,
    /// The weight represents the probability of an edge being chosen during
    /// random walk. The larger the weight, the higher chance the edge gets
    /// picked. An edge transitioning to a node that is more likely to reach the
    /// end state has larger weight than that doesn't.
    pub edge_weight_distribution: discrete_distribution,
}

/// The special character `256` (END_OF_STRING) indicates the end of the input
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StateTransition {
    pub chars_to_match: vector<i16, allocator<i16>>,
    pub next_state_id: i32,
}

impl rt::Destroy for StateTransition {
    #[inline(always)]
    unsafe fn destroy(this: *mut StateTransition) { StateTransition::destroy(&*this) }
}

impl RegexpDFAState {
    #[inline]
    pub unsafe fn is_end_state(&self) -> bool { self.next.empty() }
}

impl StateTransition {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { chars_to_match: vector::new_move(other.chars_to_match.p()), next_state_id: other.next_state_id }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { chars_to_match: vector::new_copy(other.chars_to_match.p()), next_state_id: other.next_state_id }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.chars_to_match.assign_move(other.chars_to_match.p());
        self.m().next_state_id = other.next_state_id;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.chars_to_match.destroy(); }
}

/// `edge_index` is the index for the outgoing edge in State::next
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegexpDFAEdge {
    pub from_state_id: i32,
    pub edge_index: i32,
}

impl RegexpDFAState {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().next = vector::<StateTransition, allocator<StateTransition>>::new();
        self.edge_weight_distribution.construct();
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            next: vector::new_move(other.next.p()),
            edge_weight_distribution: discrete_distribution::new_move(other.edge_weight_distribution.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            next: vector::new_copy_vector(other.next.p()),
            edge_weight_distribution: discrete_distribution::new_copy(other.edge_weight_distribution.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.next.assign_move_move(other.next.p());
        self.edge_weight_distribution.assign_move(other.edge_weight_distribution.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.edge_weight_distribution.destroy();
        self.next.destroy_2();
    }
}

impl RegexpDFA {
    #[inline]
    pub unsafe fn state_count(&self) -> usize { self.states.size() }

    #[inline]
    pub unsafe fn end_state_id(&self) -> i32 { self.end_state_id }

    #[inline]
    pub unsafe fn new() -> Self { Self { states: vector::new(), end_state_id: 0 } }

    /// We need a special character representing "end of string". This is necessary
    /// to make sure that we have exact matches: i.e., that we always reach end
    /// states with the "end of string".
    pub const END_OF_STRING: i16 = 256;
}

impl rt::Destroy for RegexpDFA {
    #[inline(always)]
    unsafe fn destroy(this: *mut RegexpDFA) { RegexpDFA::destroy(&*this) }
}

rt::forward!(RegexpDFAState as NewWithZone<Ptr<RegexpDFAState>, false, (), (), (), false>: new(other: Ptr<RegexpDFAState>) -> Self = Self::new_copy);
rt::forward!(StateTransition as NewWithZone<Ptr<StateTransition>, false, (), (), (), false>: new(other: Ptr<StateTransition>) -> Self = Self::new_move);

impl RegexpDFA {
    pub unsafe fn create(ret: Ptr<Self>, regexp: string_view) {
        *ret.m() = Self::new();
        let _dfa = rt::guard(ret);
        ret.build_entire_dfa(Self::compile_regexp(regexp));
        ret.compress_states();
        ret.compute_edge_weights();
        core::mem::forget(_dfa);
    }

    pub unsafe fn generate_string(&self, ret: Ptr<string>, mut prng: BitGenRef) {
        *ret.m() = string::new();
        let _result = rt::guard(ret);
        let mut state = self.states.front_mut();
        while !state.is_end_state() {
            // Pick a random next state by weight.
            let rand_index = state.edge_weight_distribution.call(prng.p());
            let parts = state.next.index_mut(rand_index as usize);
            ret.insert_str(
                __wrap_iter::from_ptr(ret.end_mut()),
                parts.chars_to_match.begin(),
                parts.chars_to_match.end(),
            );
            state = self.states.index_mut(parts.next_state_id as usize);
            if state.is_end_state() {
                if !(*parts.chars_to_match.back() == Self::END_OF_STRING) {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        59,
                        c"fragment.back() == kEndOfString".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<59>(Ptr::new(rt::literal(
                        b"The last character leading to the end state should be EOS!\0",
                    ))));
                }
                ret.pop_back();
                break;
            }
        }
        core::mem::forget(_result);
    }

    /// Randomly walk from the state of `from_state_id` to any state of
    /// `to_state_ids` or an end state.
    pub unsafe fn find_path(
        &self,
        ret: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
        from_state_id: i32,
        to_state_ids: Ptr<VectorI32Optional>,
        mut prng: BitGenRef,
    ) {
        *ret.m() = vector::new();
        let _path = rt::guard(ret);
        let mut cur_state_id = from_state_id;
        let mut cur_state = self.states.index_mut(cur_state_id as usize);
        if !!cur_state.is_end_state() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                74,
                c"!cur_state->is_end_state()".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<43>(Ptr::new(rt::literal(b"Cannot start a DFA path from an end state!\0"))),
            );
        }
        loop {
            // Pick a random next state.
            let offset = cur_state.edge_weight_distribution.call(prng.p());
            ret.push_back_move(RegexpDFAEdge { from_state_id: cur_state_id, edge_index: offset });
            let parts = cur_state.next.index_mut(offset as usize);
            cur_state_id = parts.next_state_id;
            cur_state = self.states.index_mut(cur_state_id as usize);
            // Reached an end state or found a state in the original path?
            if cur_state.is_end_state() || to_state_ids.index(cur_state_id as usize).has_value() {
                ret.push_back_move(RegexpDFAEdge { from_state_id: cur_state_id, edge_index: -1 });
                break;
            }
        }
        core::mem::forget(_path);
    }

    /// Randomly DFS from the state of `from_state_id` to the state of
    /// `to_state_id`, trying to find a path of length less than, if no, equal to
    /// `length`. If we have multiple such paths, randomly pick one of them. Since
    /// this (nearly) fully explores all the paths, there is no big difference in
    /// the efficiency. And we prefer DFS to BFS for better readability.
    pub unsafe fn find_path_within_length_dfs(
        &self,
        ret: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
        from_state_id: i32,
        to_state_id: i32,
        length: i32,
        mut prng: BitGenRef,
    ) {
        // Each state maintains an edge and a counter for each possible length. The
        // edge is the last edge in the path from `from_state` to the state and can
        // be used to reconstruct the path. And the counter is the number of paths
        // to the state, which can be used for reservoir sampling.
        rt::scoped!(
            VectorLastEdgeAndCounter,
            last_edges_and_counters = VectorLastEdgeAndCounter::with_n_and_value_3(
                self.states.size(),
                Ptr::to(
                    &mut rt::scoped(vector::<LastEdgeAndCounter, allocator<LastEdgeAndCounter>>::with_n(
                        length.wrapping_add(1) as usize
                    ))
                    .0
                )
            )
        );
        // Randomness for DFS. Instead of always starting to explore from edge index
        // 0, we start with a different random offset for each state.
        rt::scoped!(vector<i32, allocator<i32>>, rand_edge_offsets = vector::<i32, allocator<i32>>::new());
        rand_edge_offsets.reserve(self.states.size());
        for state in rt::each(self.states.begin_mut().__i, self.states.end_mut().__i) {
            rand_edge_offsets.push_back_move(uniform_bit_gen_ref(prng.p(), 0, state.next.size() as i32));
        }
        rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, stack = vector::from_initializer_list(initializer_list::of(&[RegexpDFAEdge { from_state_id, edge_index: 0 }])));
        loop {
            'next: {
                let RegexpDFAEdge { from_state_id: current_state_id, edge_index } = *stack.back_mut();
                if edge_index as usize == self.states.index_mut(current_state_id as usize).next.size() {
                    stack.pop_back();
                    break 'next;
                }
                let p = stack.back_mut().edge_index.p();
                *p.m() = (*p).wrapping_add(1);
                let current_path_length = stack.size() as i32;
                let real_edge_index: i32 = rt::rem(
                    edge_index.wrapping_add(*rand_edge_offsets.index_mut(current_state_id as usize)),
                    self.states.index_mut(current_state_id as usize).next.size() as i32,
                );
                let next_state_id = self
                    .states
                    .index_mut(current_state_id as usize)
                    .next
                    .index_mut(real_edge_index as usize)
                    .next_state_id;
                let p_2 = last_edges_and_counters
                    .index_mut(next_state_id as usize)
                    .index_mut(current_path_length as usize)
                    .counter
                    .p();
                *p_2.m() = (*p_2).wrapping_add(1);
                let n_path_of_current_length = *p_2;
                // Reservoir Sampling.
                if bernoulli(prng.p(), 1.0 / n_path_of_current_length as f64) {
                    last_edges_and_counters
                        .index_mut(next_state_id as usize)
                        .index_mut(current_path_length as usize)
                        .edge
                        .assign_value(RegexpDFAEdge { from_state_id: current_state_id, edge_index: real_edge_index });
                }
                if n_path_of_current_length == 1 && current_path_length != length {
                    stack.push_back_move(RegexpDFAEdge { from_state_id: next_state_id, edge_index: 0 });
                }
            }
            if stack.empty() {
                break;
            }
        }
        rt::scoped!(vector<i32, allocator<i32>>, candidate_lens = vector::<i32, allocator<i32>>::new());
        let mut len: i32 = 1;
        while len <= length {
            if last_edges_and_counters.index_mut(to_state_id as usize).index_mut(len as usize).edge.base.has_value() {
                candidate_lens.push_back_copy(len);
            }
            len = len.wrapping_add(1);
        }
        if !!candidate_lens.empty() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                147,
                c"!candidate_lens.empty()".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<20>(Ptr::new(rt::literal(b"Cannot find a path!\0"))));
        }
        let mut state_id = to_state_id;
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        let mut len =
            *candidate_lens.index_mut(uniform_bit_gen_ref(prng.p(), 0, candidate_lens.size() as i32) as usize);
        while len > 0 {
            ret.push_back_copy(
                *last_edges_and_counters.index_mut(state_id as usize).index_mut(len as usize).edge.deref_mut_2(),
            );
            state_id = ret.back_mut().from_state_id;
            len -= 1;
        }
        if !(state_id == from_state_id) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                157,
                c"state_id == from_state_id".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live().internal_stream().shl_i8::<35>(Ptr::new(rt::literal(b"Cannot find a path from from_state\0"))),
            );
        }
        reverse(ret.begin_mut(), ret.end_mut());
        core::mem::forget(_result);
    }
}

/// Each state maintains an edge and a counter for each possible length. The
/// edge is the last edge in the path from `from_state` to the state and can
/// be used to reconstruct the path. And the counter is the number of paths
/// to the state, which can be used for reservoir sampling.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LastEdgeAndCounter {
    pub edge: optional_3<RegexpDFAEdge>,
    pub counter: i32,
}

impl LastEdgeAndCounter {
    #[inline]
    pub unsafe fn new() -> Self { Self { edge: optional_3::new(), counter: 0 } }
}

rt::forward!(LastEdgeAndCounter as New: new() -> Self = Self::new);

impl RegexpDFA {
    pub unsafe fn string_to_path(
        &self,
        ret: Ptr<StatusOr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>>,
        s: string_view,
    ) {
        rt::scoped!(vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>, path = vector::<RegexpDFAEdge, allocator<RegexpDFAEdge>>::new());
        let mut state_id: i32 = 0;
        rt::scoped!(vector<i16, allocator<i16>>, characters = vector::<i16, allocator<i16>>::new());
        characters.reserve(s.size());
        for c in rt::values(s.begin().__i, s.end().__i) {
            characters.push_back_move(c as u8 as i16);
        }
        characters.push_back_copy(Self::END_OF_STRING);
        let mut cur_index: usize = 0;
        while cur_index < characters.size() {
            let edge_index = self.next_state(self.states.index(state_id as usize), characters.p(), cur_index.p());
            if !edge_index.has_value() {
                {
                    rt::object!(
                        Status,
                        t = internal_error(
                            string_view::of(c"Error while matching a string with a DFA."),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                178,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t);
                }
                return;
            }
            path.push_back_move(RegexpDFAEdge { from_state_id: state_id, edge_index: *edge_index.deref_mut() });
            state_id = self.states.index(state_id as usize).next.index(*edge_index.deref_mut() as usize).next_state_id;
        }
        if !self.states.index(state_id as usize).is_end_state() {
            {
                rt::object!(
                    Status,
                    t = invalid_argument_error(
                        string_view::of(c"Didn't reach an end state while matching a string with a DFA."),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            184,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t);
            }
            return;
        }
        if cur_index != characters.size() || path.empty() {
            {
                rt::object!(
                    Status,
                    t = internal_error(
                        string_view::of(c"Impossible case while matching a string with a DFA!"),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            188,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t);
            }
            return;
        }
        ret.construct_from_value(path.p());
    }

    pub unsafe fn path_to_string(
        &self,
        ret: Ptr<StatusOr<string>>,
        path: Ptr<vector<RegexpDFAEdge, allocator<RegexpDFAEdge>>>,
    ) {
        rt::scoped!(string, result = string::new());
        let mut next_state_id = optional_2::<i32>::new();
        let begin = path.begin();
        let end = path.end();
        while !eq_wrap_iter(begin, end) {
            let parts = begin.deref();
            if parts.from_state_id as usize >= self.states.size()
                || parts.edge_index as usize >= self.states.index(parts.from_state_id as usize).next.size()
                || (next_state_id.has_value() && ne(next_state_id.p(), parts.from_state_id.p()))
            {
                {
                    rt::object!(
                        Status,
                        t = invalid_argument_error(
                            string_view::of(c"Invalid DFA path."),
                            SourceLocation::current(
                                rt::zeroed!(PrivateTag),
                                202,
                                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".p()
                            )
                        )
                    );
                    ret.construct_from_status(t);
                }
                return;
            }
            let transition = self.states.index(parts.from_state_id as usize).next.index(parts.edge_index as usize);
            next_state_id = optional_2::from_value_2(transition.next_state_id);
            let fragment = transition.chars_to_match.p();
            result.insert_str(__wrap_iter::from_ptr(result.end_mut()), fragment.begin(), fragment.end());
            if eq_value_i32(next_state_id.p(), self.end_state_id.p()) {
                if !(*fragment.back() == Self::END_OF_STRING) {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        210,
                        c"fragment.back() == kEndOfString".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<59>(Ptr::new(rt::literal(
                        b"The last character leading to the end state should be EOS!\0",
                    ))));
                }
                result.pop_back();
            }
            begin.inc();
        }
        if ne(next_state_id.p(), self.end_state_id.p()) {
            {
                rt::object!(
                    Status,
                    t = internal_error(
                        string_view::of(c"DFA path doesn't end in the end state."),
                        SourceLocation::current(
                            rt::zeroed!(PrivateTag),
                            216,
                            c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".p()
                        )
                    )
                );
                ret.construct_from_status(t);
            }
            return;
        }
        ret.construct_from_value(result.p());
    }

    /// Given a state and the next input character, try to match the character and
    /// return the index in State::next. Return `nullopt` if the matching fails.
    pub unsafe fn next_state(
        &self,
        cur_state: Ptr<RegexpDFAState>,
        input_chars: Ptr<vector<i16, allocator<i16>>>,
        cur_index: Ptr<usize>,
    ) -> optional_2<i32> {
        let iter = lower_bound_with_comp(
            cur_state.next.begin(),
            cur_state.next.end(),
            input_chars,
            NextStateClosure { cur_index: *cur_index },
        );
        if eq_wrap_iter(iter, cur_state.next.end())
            || iter.chars_to_match.size() > input_chars.size().wrapping_sub(*cur_index)
        {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        for i in 0..iter.chars_to_match.size() {
            if *iter.chars_to_match.index(i) != *input_chars.index((*cur_index).wrapping_add(i)) {
                return optional_2::from_nullopt_t(NULLOPT);
            }
        }
        *cur_index.m() = (*cur_index).wrapping_add(iter.chars_to_match.size());
        optional_2::from_value(distance(cur_state.next.begin(), iter) as i32)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextStateClosure {
    pub cur_index: usize,
}

impl NextStateClosure {
    #[inline]
    pub unsafe fn call(&self, transition: Ptr<StateTransition>, chars: Ptr<vector<i16, allocator<i16>>>) -> bool {
        let compare_size = transition.chars_to_match.size().min(chars.size().wrapping_sub(self.cur_index));
        if !(compare_size != 0) {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                230,
                c"compare_size != 0".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<20>(Ptr::new(rt::literal(b"Nothing to compare!\0"))));
        }
        for i in 0..compare_size {
            if *transition.chars_to_match.index(i) == *chars.index(self.cur_index.wrapping_add(i)) {
                continue;
            }
            return *transition.chars_to_match.index(i) < *chars.index(self.cur_index.wrapping_add(i));
        }
        false
    }
}

impl RegexpDFA {
    pub unsafe fn compile_regexp(regexp: string_view) -> unique_ptr<Prog, default_delete<Prog>> {
        // Build the RegexpDFA for only full match.
        rt::scoped!(string, full_text_regexp = string::with_string_view(regexp, rt::zeroed!(allocator<i8>)));
        if regexp.empty() || *regexp.index(0) as u8 != b'^' {
            rt::object!(string, t = add_str_copy(c"^".p(), full_text_regexp.p()));
            full_text_regexp.assign_move(t);
        }
        if *full_text_regexp.back_mut() as u8 != b'$' {
            full_text_regexp.add_assign_2(c"$".p());
        }
        let re = Regexp::parse(full_text_regexp.to_basic_string_view(), Regexp::LIKE_PERL, Ptr::null());
        // Is the regexp valid?
        if !!re.is_null() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                262,
                c"re != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify).and(
                t.live()
                    .internal_stream()
                    .shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0")))
                    .shl_i8::<32>(Ptr::new(rt::literal(b"Invalid RE2 regular expression.\0"))),
            );
        }
        let prog = re.compile_to_prog(0);
        if !!prog.is_null() {
            rt::temp!(t, LogMessageFatal);
            construct_with_file_and_failure_msg(
                t.p().raw(),
                c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                264,
                c"prog != nullptr".as_ptr(),
            );
            rt::zeroed!(Voidify)
                .and(t.live().internal_stream().shl_i8::<24>(Ptr::new(rt::literal(b"RE2 compilation failed!\0"))));
        }
        re.decref();
        unique_ptr::with_ptr(prog)
    }

    pub unsafe fn build_entire_dfa(&self, mut compiled_regexp: unique_ptr<Prog, default_delete<Prog>>) {
        let _compiled_regexp = rt::guard(compiled_regexp.p());
        // Transition table for the states.
        rt::scoped!(VectorI32Vector, transition_table = VectorI32Vector::new());
        // Whether the state is a end state.
        rt::scoped!(VectorBool, end_vec = VectorBool::new());
        // Full match has no effect on re2::Prog::build_entire_dfa.
        let state_n = compiled_regexp.build_entire_dfa(ProgMatchKind::FirstMatch, Ptr::to(&mut rt::scoped::<function_5<*const __policy_storage, *const i32, bool>>(rt::function!({
            let transition_table = transition_table.p();
            let end_vec = end_vec.p();
            move |next: Ptr<i32>, match_: bool| {
                let mut next = next;
                if !!next.is_null() {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(t.p().raw(), c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(), 278, c"next != nullptr".as_ptr());
                    rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<40>(Ptr::new(rt::literal(b"[Failed precondition] Incorrect usage: \0"))).shl_i8::<312>(Ptr::new(rt::literal(b"The memory budget for building the state machine (DFA) for the given regular expression has been exhausted. You might try to reduce the number of states by using more specific character classes (e.g., [[:alpha:]] instead of `.`, i.e., any character) in your regular expression, or wait until the issue is fixed.\0"))));
                }
                transition_table.emplace_back_5(next.p(), Ptr::to(&mut next.offset(compiled_regexp.bytemap_range() as isize).add(1)));
                end_vec.push_back(match_.p());
            }
        })).0));
        self.states.resize_regexp_dfa_state(state_n as usize);
        let dead_state: i32 = -1;
        // Construct our own DFA graph.
        for i in 0..state_n {
            let transition_vec = transition_table.index_mut(i as usize);
            let state = self.states.index_mut(i as usize);
            let mut j: i32 = 0;
            while (j.wrapping_add(1) as usize) < transition_vec.size() {
                'next: {
                    // If `transition_vec[bytemap_idx] == state_id` at state `s`, it means
                    // that given a character `c` whose bytemap index is `bytemap_idx`,
                    // `s` will transition into state with id `state_id`. The bytemap index
                    // that equals `bytemap_range()` means the end of the string.

                    let next_state_id = *transition_vec.index_mut(j as usize);
                    if next_state_id == dead_state {
                        break 'next;
                    }
                    for c in 0..256i16 {
                        if j == *compiled_regexp.bytemap().offset(c as isize) as i32 {
                            state.next.push_back_move_2(Ptr::to(
                                &mut rt::scoped(StateTransition {
                                    chars_to_match: vector::from_initializer_list(initializer_list::of(&[c])),
                                    next_state_id,
                                })
                                .0,
                            ));
                        }
                    }
                }
                j = j.wrapping_add(1);
            }
            let final_state_id = *transition_vec.back_mut();
            if final_state_id != dead_state {
                state.next.push_back_move_2(Ptr::to(
                    &mut rt::scoped(StateTransition {
                        chars_to_match: vector::from_initializer_list(initializer_list::of(&[Self::END_OF_STRING])),
                        next_state_id: final_state_id,
                    })
                    .0,
                ));
            }
            // Sort State::next so that we can use binary search in matching.
            sort_with_comp_2::<
                _,
                Ptr<StateTransition>,
                Ptr<StateTransition>,
                __unwrap_iter_impl<__wrap_iter<Ptr<StateTransition>>>,
            >(
                state.next.begin_mut(),
                state.next.end_mut(),
                |a: Ptr<StateTransition>, b: Ptr<StateTransition>| {
                    *a.chars_to_match.front() < *b.chars_to_match.front()
                },
            );
            if end_vec.index_mut(i as usize).to_bool() {
                self.m().end_state_id = i;
            }
            if !(!end_vec.index_mut(i as usize).to_bool() || state.next.empty()) {
                rt::temp!(t, LogMessageFatal);
                construct_with_file_and_failure_msg(
                    t.p().raw(),
                    c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                    326,
                    c"(!end_vec[i] || state.next.empty())".as_ptr(),
                );
                rt::zeroed!(Voidify).and(
                    t.live()
                        .internal_stream()
                        .shl_i8::<42>(Ptr::new(rt::literal(b"An end state must have no outgoing edges!\0"))),
                );
            }
        }
    }

    /// Assign weights (the probability of being picked during random walk)
    /// for edges of the DFA so that very long strings are less likely.  All the
    /// edge weights of a state sums to 1.  A node is "safe" if it has an high
    /// chance (currently at least 50%, defined by `kProbToSafeNode`) to reach
    /// closer to the end state. We separate the edges into safe and unsafe ones.
    /// The safe edges transition to safe nodes. First we mark every end
    /// states/nodes as safe nodes. Next we start BFS from the safe nodes. For each
    /// node to be handled during the exploration, we assign
    /// `kProbToSafeNode/num_safe_edges` to each safe edge and `(1 -
    /// kProbToSafeNode)/num_of_unsafe_edges` to the unsafe ones. After that we can
    /// mark the node as safe because it has now at least 50% chance to go to
    /// another safe node, which is closer to the end nodes.
    pub unsafe fn compute_edge_weights(&self) {
        let prob_to_safe_node: f64 = 0.5;
        // A graph to record the predecessor states for every state.
        rt::scoped!(vector<VectorBool, allocator<VectorBool>>, is_predecessor = {
            let mut t = false;
            let a = self.states.size();
            rt::object!(t_2 = VectorBool::construct_with_bool(self.states.size(), t.p()));
            vector::with_n_and_value_3(a, t_2)
        });
        let mut i: i32 = 0;
        while (i as usize) < self.states.size() {
            let range = self.states.index_mut(i as usize).next.p();
            for transition in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                Ptr::to(&mut is_predecessor.index_mut(transition.next_state_id as usize).index_mut(i as usize))
                    .assign(true);
            }
            i = i.wrapping_add(1);
        }
        rt::object!(is_safe_node = VectorBool::construct_with_bool(self.states.size(), Ptr::to(&mut false)));
        // Starting from the end state, BFS to make all the state safe.
        rt::scoped!(queue<i32, deque<i32>>, q = queue::<i32, deque<i32>>::new());
        q.push_copy(self.end_state_id.p());
        loop {
            'next: {
                let state_id = *q.front::<128>();
                q.pop_2::<128>();
                if is_safe_node.index_mut(state_id as usize).to_bool() {
                    break 'next;
                }
                let mut j: i32 = 0;
                while (j as usize) < self.states.size() {
                    if is_predecessor.index_mut(state_id as usize).index_mut(j as usize).to_bool() {
                        q.push_copy(j.p());
                    }
                    j = j.wrapping_add(1);
                }
                let state = self.states.index_mut(state_id as usize);
                rt::scoped!(vector<i32, allocator<i32>>, edge_to_safe_nodes = vector::<i32, allocator<i32>>::new());
                rt::scoped!(vector<i32, allocator<i32>>, edge_to_unsafe_nodes = vector::<i32, allocator<i32>>::new());
                let mut j: i32 = 0;
                while (j as usize) < state.next.size() {
                    if is_safe_node.index_mut(state.next.index_mut(j as usize).next_state_id as usize).to_bool() {
                        edge_to_safe_nodes.push_back_copy(j);
                    } else {
                        edge_to_unsafe_nodes.push_back_copy(j);
                    }
                    j = j.wrapping_add(1);
                }
                if !(state_id == self.end_state_id || !edge_to_safe_nodes.empty()) {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        363,
                        c"state_id == end_state_id_ || !edge_to_safe_nodes.empty()".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(
                        t.live()
                            .internal_stream()
                            .shl_i8::<48>(Ptr::new(rt::literal(b"A non-end node must have at least one safe edge\0"))),
                    );
                }
                let probability_to_safe_node: f64 = if edge_to_unsafe_nodes.empty() { 1.0 } else { prob_to_safe_node };
                // Distribute `probability_to_safe_node` evenly to every edge that leads
                // to a safe node. Also distribute 1-`probability_to_safe_node` to the
                // unsafe edges.
                rt::scoped!(vector<f64, allocator<f64>>, edge_weights = vector::<f64, allocator<f64>>::with_n(state.next.size()));
                for edge_index in rt::values(edge_to_safe_nodes.begin_mut().__i, edge_to_safe_nodes.end_mut().__i) {
                    *edge_weights.index_mut(edge_index as usize).m() =
                        probability_to_safe_node / edge_to_safe_nodes.size() as f64;
                }
                for edge_index in rt::values(edge_to_unsafe_nodes.begin_mut().__i, edge_to_unsafe_nodes.end_mut().__i) {
                    *edge_weights.index_mut(edge_index as usize).m() =
                        (1.0 - probability_to_safe_node) / edge_to_unsafe_nodes.size() as f64;
                }
                Ptr::to(&mut is_safe_node.index_mut(state_id as usize)).assign(true);
                rt::object!(
                    t = discrete_distribution::construct_with_begin(edge_weights.begin_mut(), edge_weights.end_mut())
                );
                state.edge_weight_distribution.assign_move(t);
            }
            if q.empty() {
                break;
            }
        }
    }

    /// Compress the DFA so that every state except the end states have at least
    /// two outgoing states. With this condition, every non-ending states are good
    /// candidates for mutation.
    /// Compress a state if the state has only one outgoing state. For example, if we
    /// have S0-(a)->S1-(b)->S2, then we can compress S1 to S0 and get S0-(ab)->S2.
    /// We do so by setting S0's outgoing edge to S2 and append S1's matching
    /// characters to S0's edge.
    pub unsafe fn compress_states(&self) {
        rt::object!(is_dead_state = VectorBool::construct_with_bool(self.states.size(), Ptr::to(&mut false)));
        // Skip the start state as it should never be compressed.
        let mut i: usize = 1;
        while i < self.states.size() {
            'next: {
                let state = self.states.index_mut(i);
                if state.next.size() != 1 {
                    break 'next;
                }
                let parts = state.next.index_mut(0);
                if !(parts.next_state_id as usize != i) {
                    rt::temp!(t, LogMessageFatal);
                    construct_with_file_and_failure_msg(
                        t.p().raw(),
                        c"../../third_party/fuzztest/src/fuzztest/internal/domains/regexp_dfa.cc".as_ptr(),
                        399,
                        c"next_state_id != i".as_ptr(),
                    );
                    rt::zeroed!(Voidify).and(t.live().internal_stream().shl_i8::<59>(Ptr::new(rt::literal(
                        b"A self-loop state should have at least two outgoing edges.\0",
                    ))));
                }
                let mut j: usize = 0;
                while j < self.states.size() {
                    let range = self.states.index_mut(j).next.p();
                    let begin = range.begin_mut();
                    let end = range.end_mut();
                    while !eq_wrap_iter(begin, end) {
                        let parts_2 = begin.deref();
                        if parts_2.next_state_id as usize == i {
                            parts_2.chars_to_match.insert_copy_with_last(
                                __wrap_iter::from_ptr(parts_2.chars_to_match.end_mut()),
                                parts.chars_to_match.begin(),
                                parts.chars_to_match.end(),
                            );
                            parts_2.m().next_state_id = parts.next_state_id;
                        }
                        begin.inc();
                    }
                    j += 1;
                }
                Ptr::to(&mut is_dead_state.index_mut(i)).assign(true);
            }
            i += 1;
        }
        // Remove dead states.
        rt::scoped!(FlatHashMapI32I32, state_id_map = FlatHashMapI32I32::new_2());
        let mut live_state_num: i32 = 0;
        let mut i: i32 = 0;
        while (i as usize) < self.states.size() {
            'next: {
                if is_dead_state.index_mut(i as usize).to_bool() {
                    break 'next;
                }
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, i32>>>::index_flat_hash_map_policy::<
                    i32,
                    i32,
                    i32,
                    RawHashSetIteratorI32FlatHashMapPolicyI32,
                >(&state_id_map, i.p())
                .m() = live_state_num;
                if self.states.index_mut(i as usize).is_end_state() {
                    self.m().end_state_id = live_state_num;
                }
                if live_state_num != i {
                    self.states.index_mut(live_state_num as usize).assign_move(self.states.index_mut(i as usize));
                }
                live_state_num = live_state_num.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        self.states.resize_regexp_dfa_state(live_state_num as usize);
        // Fix the indexes in `states`.
        for state in rt::each(self.states.begin_mut().__i, self.states.end_mut().__i) {
            for transition_edge in rt::each(state.next.begin_mut().__i, state.next.end_mut().__i) {
                transition_edge.m().next_state_id =
                    *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<i32, i32>>>::index_flat_hash_map_policy::<
                        i32,
                        i32,
                        i32,
                        RawHashSetIteratorI32FlatHashMapPolicyI32,
                    >(&state_id_map, transition_edge.next_state_id.p());
            }
        }
    }
}
